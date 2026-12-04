// Estado da conexão com o drone e ações de alto nível usadas pela UI.
//
// A sessão começa quando o app abre (`startSession`): o núcleo procura o drone
// em segundo plano, conecta quando o aparelho entra no Wi-Fi dele e reconecta
// sozinho se o link cair. Não há tela de conexão.

import { getBackend, type Backend } from './backend';
import { CONDITIONS } from './conditions';
import { errorText } from './format';
import { logsHint, platform } from './platform.svelte';
import { safetyFromSettings, settings, videoFromSettings } from './settings.svelte';
import { toast } from './toasts.svelte';
import type { Action, Calibration, Condition, DroneEvent, FlightSummary, Telemetry, VideoStats } from './types';

export type ConnState = 'searching' | 'connected';

interface DroneState {
  conn: ConnState;
  /** Procurando: o aparelho está no Wi-Fi do drone (senão nada é tentado). */
  onDroneWifi: boolean;
  /** Procurando: handshakes já tentados. */
  attempt: number;
  /** Já conectou nesta sessão (procurar de novo = reconectar). */
  everConnected: boolean;
  telemetry: Telemetry | null;
  telemetryAt: number;
  linkLost: boolean;
  /** Rótulo da ação em andamento (ex.: "Taking off"). */
  busy: string | null;
  videoOn: boolean;
  /** Resumo do vídeo no último segundo. */
  video: VideoStats | null;
  noState: boolean;
  noVideo: boolean;
  /** Condições que costumam deixar o voo instável (pouca luz, vento...). */
  conditions: Condition[];
  /** Calibração da IMU em andamento ou o resultado da última. */
  calibration: Calibration | null;
  confirmClose: boolean;
  /** Gravação em andamento (início em performance.now()). */
  recording: { since: number; path: string } | null;
}

const IDLE = {
  conn: 'searching' as ConnState,
  onDroneWifi: false,
  attempt: 0,
  everConnected: false,
  telemetry: null,
  telemetryAt: 0,
  linkLost: false,
  busy: null,
  videoOn: false,
  video: null,
  noState: false,
  noVideo: false,
  conditions: [],
  calibration: null,
  recording: null,
};

export const drone: DroneState = $state({ ...IDLE, confirmClose: false });

let backend: Backend | null = null;
const batteryAlerts = new Set<number>();
type Listener = (level: 'warn' | 'critical') => void;
const lowBatteryListeners = new Set<Listener>();

export function onLowBattery(cb: Listener): () => void {
  lowBatteryListeners.add(cb);
  return () => lowBatteryListeners.delete(cb);
}

export async function initDrone(): Promise<Backend> {
  if (backend) return backend;
  backend = await getBackend();
  backend.onEvent(handleEvent);
  backend.onCloseRequest(() => (drone.confirmClose = true));
  return backend;
}

export function isFlying(): boolean {
  return drone.telemetry?.flying === true;
}

function reset(): void {
  Object.assign(drone, { ...IDLE, conditions: [] });
  batteryAlerts.clear();
}

/** Começa a sessão com o endereço das configurações (e recomeça quando ele muda). */
export async function startSession(): Promise<void> {
  const b = await initDrone();
  reset();
  try {
    await b.start({
      drone_ip: settings.droneIp.trim(),
      safety: safetyFromSettings(settings),
      video: videoFromSettings(settings),
      utc_offset_min: -new Date().getTimezoneOffset(),
    });
  } catch (e) {
    toast('error', "Couldn't start the connection", errorText(e));
  }
}

function handleEvent(e: DroneEvent): void {
  switch (e.type) {
    case 'telemetry':
      drone.telemetry = e.data;
      drone.telemetryAt = performance.now();
      checkBattery(e.data);
      break;
    case 'warning':
      if (e.code === 'no_state') drone.noState = true;
      if (e.code === 'no_video') drone.noVideo = true;
      if (e.code === 'link_lost') drone.linkLost = true;
      if (e.code === 'link_restored') drone.linkLost = false;
      toast(e.code === 'link_restored' ? 'ok' : 'warn', warningTitle(e.code), e.message, 9000);
      break;
    case 'conditions':
      drone.conditions = e.active;
      break;
    case 'video_stats':
      drone.video = { fps: e.fps, kbps: e.kbps, loss_pct: e.loss_pct, level: e.level };
      break;
    case 'photo_saved':
      toast('ok', 'Photo saved', e.path);
      break;
    case 'flight_report':
      reportToast(e.path, e.summary);
      break;
    case 'calibration':
      drone.calibration = { steps: e.steps, progress: e.progress, state: e.state };
      if (e.state === 'done') toast('ok', 'Calibration finished', 'Turn the drone off and on to apply it.', 15000);
      break;
    case 'searching':
      drone.conn = 'searching';
      drone.attempt = e.attempt;
      drone.onDroneWifi = e.on_drone_wifi;
      if (drone.everConnected) drone.linkLost = true;
      break;
    case 'connected': {
      const first = !drone.everConnected;
      drone.conn = 'connected';
      drone.attempt = 0;
      drone.everConnected = true;
      // Depois de uma reconexão o núcleo já religou o vídeo, mas uma calibração
      // em andamento deixa de ser acompanhada.
      if (drone.calibration?.state === 'running') drone.calibration = null;
      if (first && settings.autoStartVideo) void startVideo();
      break;
    }
    case 'disconnected':
      // A sessão terminou (o endereço mudou ou o app está fechando).
      reset();
      break;
  }
}

function reportToast(path: string | null, s: FlightSummary): void {
  const [min, sec] = [Math.floor(s.duration_s / 60), s.duration_s % 60];
  const parts = [min > 0 ? `${min} min ${sec} s` : `${sec} s`];
  if (s.battery_start !== null && s.battery_end !== null) {
    parts.push(`battery ${s.battery_start}% → ${s.battery_end}%`);
  }
  const n = s.causes.length;
  parts.push(n === 0 ? 'nothing unusual' : n === 1 ? '1 possible cause' : `${n} possible causes`);
  let body = parts.join(' · ');
  // No celular não há como abrir o navegador por aqui: o usuário abre o arquivo.
  if (path && platform.mobile) body += `. The full report is ${logsHint()}.`;
  const open = (p: string) => void backend?.openReport(p).catch((e) => toast('error', 'Report', errorText(e)));
  const canOpen = path && !platform.mobile && backend?.kind === 'tauri';
  const action = canOpen ? { label: 'Open report', run: () => open(path) } : undefined;
  toast(n > 0 ? 'warn' : 'ok', s.interrupted ? 'Flight interrupted' : 'Flight finished', body, 15000, action);
}

function warningTitle(code: string): string {
  if (code in CONDITIONS) return CONDITIONS[code as Condition].label;
  return (
    {
      no_state: 'Telemetry blocked',
      no_video: 'No video',
      link_lost: 'Unstable link',
      link_restored: 'Link restored',
      auto_land: 'Auto landing',
    } as Record<string, string>
  )[code] ?? 'Warning';
}

function checkBattery(t: Telemetry): void {
  if (t.battery === null || !t.flying) return;
  for (const [level, kind, title, body] of [
    [20, 'warn', 'Battery at 20%', 'Plan your landing.'],
    [15, 'critical', 'Battery at 15%', 'Land now.'],
  ] as const) {
    if (t.battery <= level && !batteryAlerts.has(level)) {
      batteryAlerts.add(level);
      toast(kind === 'critical' ? 'error' : 'warn', title, body);
      lowBatteryListeners.forEach((cb) => cb(kind));
    }
  }
}

export async function startVideo(): Promise<void> {
  if (await run({ type: 'stream_on' }, null)) drone.videoOn = true;
}

export async function stopVideo(): Promise<void> {
  if (await run({ type: 'stream_off' }, null)) {
    drone.videoOn = false;
    drone.video = null;
  }
}

/** Executa uma ação; erros viram toasts. `label` mostra um indicador de progresso. */
export async function run(action: Action, label: string | null = describe(action)): Promise<boolean> {
  if (!backend || drone.conn !== 'connected') return false;
  if (label) drone.busy = label;
  try {
    await backend.action(action);
    return true;
  } catch (e) {
    toast('error', `${label ?? 'Command'} failed`, errorText(e));
    return false;
  } finally {
    if (label && drone.busy === label) drone.busy = null;
  }
}

/** Emergência: corta os motores na hora, sem fila. */
export function emergency(): void {
  if (!backend || drone.conn !== 'connected') return;
  void backend.action({ type: 'emergency' }).catch((e) => toast('error', 'Emergency stop failed', errorText(e)));
  toast('error', 'EMERGENCY STOP', 'Motors cut.');
}

/** Altura máxima para a calibração do centro de massa (igual à do tello-core). */
export const COG_MAX_HEIGHT_CM = 150;

/** Calibração do centro de massa (experimental): o drone precisa estar pairando baixo. */
export async function calibrateCog(): Promise<void> {
  if (!backend || drone.conn !== 'connected') return;
  const ok = confirm(
    'Experimental: the manufacturer does not document this command.\n\n' +
      'Do it indoors, with room around the drone and away from people, with a finger on Emergency. ' +
      "After sending it, don't touch the sticks for a few seconds. Continue?",
  );
  if (!ok) return;
  const label = 'Calibrating center of gravity';
  drone.busy = label;
  try {
    const reply = await backend.action({ type: 'calibrate_cog' });
    const confirmed = reply === 'ok';
    toast(
      confirmed ? 'ok' : 'warn',
      confirmed ? 'The drone accepted the calibration' : 'Sent, but the drone did not confirm',
      "Let it hover without touching the sticks for a few seconds, then land. The drone's reply is in the log.",
      12000,
    );
  } catch (e) {
    toast('error', 'Calibration refused', errorText(e));
  } finally {
    if (drone.busy === label) drone.busy = null;
  }
}

export function applySafety(): void {
  backend?.setSafety(safetyFromSettings(settings));
}

export function applyVideo(): void {
  backend?.setVideoPolicy(videoFromSettings(settings));
}

export async function landAndQuit(): Promise<void> {
  drone.confirmClose = false;
  await backend?.landAndQuit();
}

export function backendRef(): Backend | null {
  return backend;
}

function describe(a: Action): string {
  switch (a.type) {
    case 'takeoff':
      return 'Taking off';
    case 'land':
      return 'Landing';
    case 'throw_and_go':
      return 'Throw the drone';
    case 'palm_land':
      return 'Palm landing';
    case 'flip':
      return 'Flip';
    case 'smart_video':
      return 'EZ Shot';
    case 'take_photo':
      return 'Taking photo';
    default:
      return 'Command';
  }
}

/** Sem link e sem o drone no ar: o painel de procura cobre o vídeo. No ar, só um aviso no HUD. */
export function showLinkPanel(): boolean {
  return drone.conn === 'searching' && !(drone.everConnected && isFlying());
}
