// Ações de voo de alto nível, compartilhadas por botões, teclado e controle.

import { stopAutopilot } from '../ai/autopilot.svelte';
import { interruptGestures } from '../ai/gestures.svelte';
import { backendRef, drone, emergency as droneEmergency, isFlying, run, startVideo, stopVideo } from './drone.svelte';
import { errorText, stamp } from './format';
import { toast } from './toasts.svelte';
import type { FlipDir } from './types';

const HOLD_MS = 1000;
export const MIN_FLIP_BATTERY = 50;

/** Progresso (0..1) do "segure para decolar", visível na UI. */
export const hold = $state({ takeoff: 0 });

let holdStart = 0;
let holdFrame = 0;

export function beginTakeoffHold(): void {
  if (drone.conn !== 'connected' || isFlying() || drone.busy || holdStart) return;
  holdStart = performance.now();
  const step = () => {
    if (!holdStart) return;
    hold.takeoff = Math.min(1, (performance.now() - holdStart) / HOLD_MS);
    if (hold.takeoff >= 1) {
      endTakeoffHold();
      void run({ type: 'takeoff' });
      return;
    }
    holdFrame = requestAnimationFrame(step);
  };
  holdFrame = requestAnimationFrame(step);
}

export function endTakeoffHold(): void {
  holdStart = 0;
  cancelAnimationFrame(holdFrame);
  hold.takeoff = 0;
}

export function land(): void {
  stopAutopilot('Landing', 'info');
  interruptGestures();
  void run({ type: 'land' });
}

export function hover(): void {
  stopAutopilot('Hover', 'info');
  interruptGestures();
  void run({ type: 'stop' }, null);
}

export function emergency(): void {
  stopAutopilot('Emergency stop');
  interruptGestures();
  droneEmergency();
}

export interface FlipCheck {
  ok: boolean;
  reason?: string;
}

export function canFlip(): FlipCheck {
  if (drone.conn !== 'connected') return { ok: false, reason: 'Not connected' };
  if (!isFlying()) return { ok: false, reason: 'Take off before flipping' };
  const bat = drone.telemetry?.battery ?? 0;
  if (bat < MIN_FLIP_BATTERY) return { ok: false, reason: `Flips need at least ${MIN_FLIP_BATTERY}% battery` };
  return { ok: true };
}

export function flip(dir: FlipDir): void {
  const check = canFlip();
  if (!check.ok) {
    toast('warn', 'Flip unavailable', check.reason);
    return;
  }
  void run({ type: 'flip', dir });
}

export function throwAndGo(): void {
  if (drone.conn !== 'connected' || isFlying()) return;
  toast('info', 'Throw & Go', 'Toss the drone forward within the next 5 seconds.');
  void run({ type: 'throw_and_go' });
}

export function palmLand(): void {
  if (!isFlying()) return;
  toast('info', 'Palm landing', 'Hold your open hand under the drone.');
  void run({ type: 'palm_land' });
}

let fastMode = false;

export function toggleFastMode(): void {
  if (drone.conn !== 'connected') return;
  fastMode = !fastMode;
  void run({ type: 'set_fast_mode', on: fastMode }, null).then((ok) => {
    if (ok) toast('info', fastMode ? 'Fast mode on' : 'Fast mode off');
    else fastMode = !fastMode;
  });
}

export function toggleVideo(): void {
  void (drone.videoOn ? stopVideo() : startVideo());
}

/** Liga/desliga a gravação do vídeo em MP4 (liga o vídeo se preciso). */
export async function toggleRecording(): Promise<void> {
  const backend = backendRef();
  if (!backend || drone.conn !== 'connected') return;
  try {
    if (drone.recording) {
      const r = await backend.stopRecording();
      drone.recording = null;
      toast('ok', `Video saved (${r.seconds.toFixed(0)} s)`, r.path);
    } else {
      if (!drone.videoOn) await startVideo();
      const path = await backend.startRecording(stamp());
      drone.recording = { since: performance.now(), path };
    }
  } catch (e) {
    drone.recording = null;
    toast('error', 'Recording failed', errorText(e));
  }
}

/** Foto de 5 MP tirada pela câmera do drone (chega pelo protocolo e é salva no aparelho). */
export function photo(): void {
  void run({ type: 'take_photo' });
}
