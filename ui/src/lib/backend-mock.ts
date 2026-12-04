// Backend simulado para desenvolver a UI no navegador (npm run dev) e para os
// testes com Playwright. Imita o comportamento do tello-core + simulador.

import { accessUnits, type AccessUnit } from '../video/h264';
import { Emitter, type Backend, type FolderKind } from './backend';
import { CONDITIONS } from './conditions';
import { stamp, VIDEO_MBPS } from './format';
import type {
  Action,
  Condition,
  Config,
  DroneEvent,
  FlightSummary,
  LogEntry,
  PlatformInfo,
  RecordingResult,
  Safety,
  Sticks,
  Telemetry,
  VideoPacket,
  VideoPolicy,
} from './types';
import { NEUTRAL } from './types';

const fixtureUrl = new URL('../../../crates/tello-sim/fixtures/sample.h264', import.meta.url).href;

const delay = (ms: number) => new Promise((r) => setTimeout(r, ms));
const param = (name: string) => new URLSearchParams(location.search).get(name);

export class MockBackend implements Backend {
  readonly kind = 'mock' as const;
  private events = new Emitter<DroneEvent>();
  private video = new Emitter<VideoPacket>();
  private logs = new Emitter<LogEntry[]>();
  private close = new Emitter<void>();
  private log: LogEntry[] = [];
  private t0 = performance.now();

  private connected = false;
  private safety: Safety = { stick_limit: 0.4, max_height_cm: 300, auto_land_battery: 10, stick_timeout_ms: 500 };
  private sticks: Sticks = NEUTRAL;
  private sticksAt = 0;
  private flying = false;
  private height = 0;
  private yaw = 0;
  private battery = 87;
  private motorTime = 0;
  private streaming = false;
  private frames: AccessUnit[] | null = null;
  private timers: number[] = [];
  /** Início do voo (performance.now()) e bateria na decolagem, para o resumo do pouso. */
  private flightStart = 0;
  private flightBattery = 0;
  /** Simula a queda do Wi-Fi: a telemetria para de chegar. */
  private offline = false;
  private videoTimer = 0;
  private statsTimer = 0;
  private videoPolicy: VideoPolicy = { adaptive: true, level: 4 };
  private frameIndex = 0;
  private seq = 0;

  /** `?mobile=1` (ou `?mobile=ios`) simula o app no celular. */
  platform(): Promise<PlatformInfo> {
    const mobile = new URLSearchParams(location.search).get('mobile');
    if (!mobile) return Promise.resolve({ os: 'web', mobile: false });
    return Promise.resolve({ os: mobile === 'ios' ? 'ios' : 'android', mobile: true });
  }

  /**
   * Como o núcleo: procura o drone e conecta sozinho. `?search=wifi` fica fora do
   * Wi-Fi do drone; `?search=drone` fica no Wi-Fi, mas o drone não responde.
   */
  async start(config: Config): Promise<void> {
    if (this.connected || this.timers.length) await this.stop();
    this.safety = config.safety;
    this.videoPolicy = config.video;
    this.record('info', 'core', `looking for the drone at ${config.drone_ip} (simulated)`);
    const search = param('search');
    if (search === 'wifi') {
      this.record('info', 'core', "not on the drone's Wi-Fi (local IP: 10.0.0.12)");
      this.events.emit({ type: 'searching', attempt: 0, on_drone_wifi: false });
      return;
    }
    if (search === 'drone') {
      let attempt = 0;
      const knock = () => {
        attempt++;
        this.record('tx', 'app', 'conn_req (video on port 6038)');
        this.events.emit({ type: 'searching', attempt, on_drone_wifi: true });
      };
      knock();
      this.timers.push(window.setInterval(knock, 2000));
      return;
    }
    this.events.emit({ type: 'searching', attempt: 1, on_drone_wifi: true });
    this.timers.push(window.setTimeout(() => this.connect(), 800));
  }

  private connect(): void {
    this.connected = true;
    this.record('tx', 'app', 'conn_req (video on port 6038)');
    this.record('rx', 'app', 'conn_ack');
    this.record('info', 'core', 'connected');
    this.timers.push(window.setInterval(() => this.tick(), 100));
    this.events.emit({ type: 'connected' });
    this.mockConditions();
    this.mockLinkDrop();
  }

  /** `?linkdrop=1` derruba o link 3 s depois de conectar e reconecta na 3ª tentativa. */
  private mockLinkDrop(): void {
    if (!param('linkdrop')) return;
    const at = (s: number, f: () => void) => this.timers.push(window.setTimeout(f, s * 1000));
    at(3, () => (this.offline = true));
    at(6, () =>
      this.events.emit({
        type: 'warning',
        code: 'link_lost',
        message: "Telemetry stopped arriving. Check the drone's Wi-Fi.",
      }),
    );
    for (const attempt of [1, 2, 3]) {
      at(6 + attempt * 2, () => this.events.emit({ type: 'searching', attempt, on_drone_wifi: true }));
    }
    at(13, () => {
      this.offline = false;
      if (this.connected) this.events.emit({ type: 'connected' });
      this.events.emit({ type: 'warning', code: 'link_restored', message: 'Telemetry is arriving again.' });
    });
  }

  /** `?conditions=low_light,wind` simula os avisos de condição de voo. */
  private mockConditions(): void {
    const list = param('conditions');
    if (!list) return;
    const active = list.split(',').filter((c): c is Condition => c in CONDITIONS);
    window.setTimeout(() => {
      for (const c of active) {
        this.events.emit({ type: 'warning', code: c, message: `Simulated warning: ${CONDITIONS[c].label}.` });
      }
      this.events.emit({ type: 'conditions', active });
    }, 1500);
  }

  private async stop(): Promise<void> {
    this.timers.forEach(clearInterval);
    this.timers = [];
    this.offline = false;
    this.stopVideo();
    this.connected = false;
    this.flying = false;
    this.height = 0;
    this.record('info', 'core', 'disconnected');
    this.events.emit({ type: 'disconnected', reason: 'session closed' });
  }

  async action(a: Action): Promise<string> {
    if (!this.connected) throw 'not connected';
    if (this.offline) throw 'the drone is not connected right now; try again once it reconnects';
    this.record('tx', 'app', JSON.stringify(a));
    switch (a.type) {
      case 'takeoff':
        if (this.flying) throw 'the drone refused the command: takeoff refused (code 0x01)';
        await delay(1200);
        this.flying = true;
        this.height = 80;
        this.flightStart = performance.now();
        this.flightBattery = Math.round(this.battery);
        break;
      case 'throw_and_go':
        await delay(1500);
        this.flying = true;
        this.height = 120;
        break;
      case 'land':
      case 'palm_land':
        await delay(1200);
        this.flying = false;
        this.height = 0;
        this.flightReport();
        break;
      case 'emergency':
        this.flying = false;
        this.height = 0;
        break;
      case 'calibrate_imu':
        if (this.flying) throw 'the drone refused the command: land the drone before calibrating the IMU';
        this.mockCalibration();
        break;
      case 'calibrate_cog':
        if (!this.flying) {
          throw 'the drone refused the command: take off and let the drone hover before calibrating the center of gravity';
        }
        if (this.height > 150) throw 'the drone refused the command: come down below 1.5 m before calibrating';
        await delay(400);
        break;
      case 'flip':
        if (!this.flying || this.battery < 50) throw 'the drone refused the command: flip refused (code 0x01)';
        await delay(900);
        break;
      case 'stream_on':
        await this.startVideo();
        break;
      case 'stream_off':
        this.stopVideo();
        break;
      case 'take_photo':
        await delay(800);
        this.events.emit({ type: 'photo_saved', path: 'C:\\Users\\you\\Pictures\\Tello Pilot\\tello-photo.jpg' });
        break;
      case 'smart_video':
        if (!this.flying) throw 'the drone refused the command: smart_video refused (code 0x01)';
        break;
      default:
        await delay(100);
    }
    this.record('rx', 'app', 'ok');
    return 'ok';
  }

  setSticks(sticks: Sticks): void {
    this.sticks = sticks;
    this.sticksAt = performance.now();
  }

  setSafety(safety: Safety): void {
    this.safety = safety;
  }

  setVideoPolicy(policy: VideoPolicy): void {
    this.videoPolicy = policy;
  }

  onEvent(cb: (e: DroneEvent) => void) {
    return this.events.on(cb);
  }

  onVideo(cb: (p: VideoPacket) => void) {
    return this.video.on(cb);
  }

  onLog(cb: (entries: LogEntry[]) => void) {
    return this.logs.on(cb);
  }

  onCloseRequest(cb: () => void) {
    return this.close.on(cb);
  }

  async logSnapshot(): Promise<LogEntry[]> {
    return [...this.log];
  }

  async exportLog(stamp: string): Promise<string> {
    return `Documents/Tello Pilot/logs/tello-log-${stamp}.jsonl (simulated)`;
  }

  private recordingSince = 0;

  async startRecording(stamp: string): Promise<string> {
    this.recordingSince = performance.now();
    return `Videos/Tello Pilot/tello-video-${stamp}.mp4 (simulated)`;
  }

  async stopRecording(): Promise<RecordingResult> {
    const seconds = (performance.now() - this.recordingSince) / 1000;
    return { path: 'Videos/Tello Pilot/tello-video.mp4 (simulated)', frames: Math.round(seconds * 30), seconds };
  }

  async openFolder(_kind: FolderKind): Promise<void> {}

  async openReport(_path: string): Promise<void> {}

  async logNote(text: string): Promise<void> {
    console.info(`[log] ui: ${text}`);
  }

  /** Uma posição a cada 2 s, como alguém girando o drone com calma. */
  private mockCalibration(): void {
    this.events.emit({ type: 'calibration', steps: 0, progress: 0, state: 'running' });
    for (let i = 1; i <= 12; i++) {
      this.timers.push(
        window.setTimeout(() => {
          const progress = Math.round((i / 12) * 100);
          const state = i === 12 ? 'done' : 'running';
          this.events.emit({ type: 'calibration', steps: Math.floor(i / 2), progress, state });
        }, i * 1000),
      );
    }
  }

  /** Resumo como o do tello-core; com `?conditions=` aparece uma causa. */
  private flightReport(): void {
    const conditions = param('conditions');
    const seconds = (performance.now() - this.flightStart) / 1000;
    const summary: FlightSummary = {
      started_unix_ms: Date.now() - seconds * 1000,
      duration_s: Math.round(seconds),
      interrupted: false,
      battery_start: this.flightBattery,
      battery_end: Math.round(this.battery),
      max_height_cm: 180,
      wifi_min: 72,
      wifi_avg: 88,
      video_loss_avg: 0.4,
      warnings: conditions ? conditions.split(',').length : 0,
      link_lost_s: 0,
      causes: conditions ? ['Too dark for the downward camera during 40% of the flight: the drone loses track of the ground and drifts.'] : [],
    };
    const path = `C:\\Users\\you\\Documents\\Tello Pilot\\logs\\flight-${stamp()}.html`;
    this.events.emit({ type: 'flight_report', path, summary });
  }

  async landAndQuit(): Promise<void> {
    await this.stop();
  }

  private effectiveSticks(): Sticks {
    if (performance.now() - this.sticksAt > this.safety.stick_timeout_ms) return NEUTRAL;
    const k = this.safety.stick_limit;
    const c = (v: number) => Math.max(-1, Math.min(1, v)) * k;
    const s = { roll: c(this.sticks.roll), pitch: c(this.sticks.pitch), throttle: c(this.sticks.throttle), yaw: c(this.sticks.yaw) };
    const max = this.safety.max_height_cm;
    if (max !== null && this.height >= max - 10 && s.throttle > 0) s.throttle = 0;
    return s;
  }

  private tick(): void {
    if (this.offline) return;
    const dt = 0.1;
    const s = this.effectiveSticks();
    if (this.flying) {
      this.height = Math.max(20, Math.min(1000, this.height + s.throttle * 100 * dt));
      this.yaw = (((this.yaw + s.yaw * 90 * dt + 180) % 360) + 360) % 360 - 180;
      this.motorTime += dt;
      this.battery = Math.max(0, this.battery - dt / 20);
    }
    const t: Telemetry = {
      battery: Math.round(this.battery),
      height_cm: this.flying ? Math.round(this.height) : 0,
      pitch_deg: this.flying ? Math.round(-s.pitch * 15) : 0,
      roll_deg: this.flying ? Math.round(s.roll * 15) : 0,
      yaw_deg: Math.round(this.yaw),
      speed_x: this.flying ? Math.round(s.pitch * 30) : 0,
      speed_y: this.flying ? Math.round(s.roll * 30) : 0,
      speed_z: this.flying ? Math.round(-s.throttle * 10) : 0,
      flight_time_s: Math.round(this.motorTime),
      wifi_strength: 90,
      flying: this.flying,
      battery_low: this.battery < 20,
      light_strength: 0,
      fast_mode: null,
      wind: false,
      wifi_interference: 0,
    };
    this.events.emit({ type: 'telemetry', data: t });
    if (Math.random() < 0.3) this.record('rx', 'app', `flight (0x0056) h:${t.height_cm} bat:${t.battery}`);
  }

  private async startVideo(): Promise<void> {
    if (!this.frames) {
      const buf = new Uint8Array(await (await fetch(fixtureUrl)).arrayBuffer());
      this.frames = accessUnits(buf);
    }
    if (this.streaming) return;
    this.streaming = true;
    this.frameIndex = 0;
    this.videoTimer = window.setInterval(() => {
      const frames = this.frames!;
      const f = frames[this.frameIndex % frames.length];
      this.frameIndex++;
      this.video.emit({ data: f.data, key: f.key, hasSps: f.hasSps, seq: ++this.seq });
    }, 1000 / 30);
    this.statsTimer = window.setInterval(() => this.videoStats(), 1000);
  }

  /** Resumo do vídeo como o do tello-core; `?videoloss=8` simula perda de pacotes. */
  private videoStats(): void {
    const p = this.videoPolicy;
    const loss = Number(param('videoloss') ?? 0);
    const level = p.adaptive || p.level > 0 ? Math.max(1, p.level - (loss > 5 ? 1 : 0)) : null;
    this.events.emit({
      type: 'video_stats',
      fps: 30,
      kbps: level ? Math.round(VIDEO_MBPS[level] * 900) : 2400,
      loss_pct: loss,
      level,
    });
  }

  private stopVideo(): void {
    this.streaming = false;
    clearInterval(this.videoTimer);
    clearInterval(this.statsTimer);
  }

  private record(dir: LogEntry['dir'], ch: LogEntry['ch'], text: string): void {
    const e: LogEntry = { t_ms: Math.round(performance.now() - this.t0), dir, ch, text };
    this.log.push(e);
    if (this.log.length > 5000) this.log.shift();
    this.logs.emit([e]);
  }
}
