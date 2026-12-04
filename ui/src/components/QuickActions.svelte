<script lang="ts">
  // Botões grandes sobre o vídeo no layout compacto (celular): decolar/pousar e
  // pairar à esquerda, foto e gravação à direita, como no app oficial. O seguir
  // e os gestos da IA ficam ao lado, para não descer até os sticks.
  import { elapsed } from '../lib/clock.svelte';
  import { beginTakeoffHold, endTakeoffHold, hold, hover, land, photo, toggleRecording } from '../lib/commands.svelte';
  import { drone, isFlying } from '../lib/drone.svelte';
  import { settings } from '../lib/settings.svelte';
  import { autopilot, toggleFollow } from '../ai/autopilot.svelte';
  import { gestures, toggleGestures } from '../ai/gestures.svelte';
  import Icon from './Icon.svelte';

  const online = $derived(drone.conn === 'connected');
  const flying = $derived(isFlying());
  const busy = $derived(!!drone.busy);
</script>

<div class="col left">
  {#if flying}
    <button class="act big land" disabled={!online || busy} onclick={land} aria-label="Land">
      <Icon name="plane-landing" size={22} />
      <span>Land</span>
    </button>
  {:else}
    <button
      class="act big takeoff"
      style="--p: {hold.takeoff}"
      disabled={!online || busy}
      onpointerdown={beginTakeoffHold}
      onpointerup={endTakeoffHold}
      onpointerleave={endTakeoffHold}
      onpointercancel={endTakeoffHold}
      aria-label="Hold to take off"
    >
      <Icon name="plane-takeoff" size={22} />
      <span>Hold</span>
    </button>
  {/if}
  <button class="act" disabled={!online || !flying} onclick={hover} aria-label="Hover">
    <Icon name="pause" size={18} />
    <span>Hover</span>
  </button>
  {#if settings.aiEnabled}
    <button
      class="act follow"
      class:on={autopilot.follow || autopilot.selecting}
      disabled={!drone.videoOn && !autopilot.follow}
      onclick={toggleFollow}
      aria-label={autopilot.follow ? 'Stop following' : autopilot.selecting ? 'Cancel choosing' : 'Follow'}
    >
      <Icon name="scan-eye" size={18} />
      <span>{autopilot.follow ? 'Stop' : autopilot.selecting ? 'Cancel' : 'Follow'}</span>
    </button>
    <button
      class="act gestures"
      class:on={gestures.on}
      disabled={!drone.videoOn && !gestures.on}
      onclick={toggleGestures}
      aria-label={gestures.on ? 'Turn gestures off' : 'Gestures'}
    >
      <Icon name="hand" size={18} />
      <span>Gestures</span>
    </button>
  {/if}
</div>

<div class="col right">
  <button class="act big shutter" disabled={!online} onclick={photo} aria-label="Photo">
    <Icon name="camera" size={22} />
    <span>Photo</span>
  </button>
  <button
    class="act rec"
    class:recording={!!drone.recording}
    disabled={!online && !drone.recording}
    onclick={toggleRecording}
    aria-label="Record video"
  >
    {#if drone.recording}
      <span class="rec-dot"></span>
      <span class="num">{elapsed(drone.recording.since)}</span>
    {:else}
      <Icon name="circle-dot" size={18} />
      <span>Record</span>
    {/if}
  </button>
</div>

<style>
  .col {
    position: absolute;
    top: 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .left {
    left: calc(12px + var(--safe-left));
    display: grid;
    grid-template-columns: 64px;
    grid-auto-columns: 52px;
    justify-items: center;
    align-items: center;
  }

  .left .follow {
    grid-area: 1 / 2;
  }

  .left .gestures {
    grid-area: 2 / 2;
  }

  .right {
    right: calc(12px + var(--safe-right));
  }

  .act {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1px;
    width: 52px;
    height: 52px;
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 50%;
    background: rgb(0 0 0 / 0.55);
    color: var(--hud);
    font-size: 10px;
    font-weight: 500;
    touch-action: none;
    cursor: pointer;
  }

  .act.big {
    width: 64px;
    height: 64px;
    font-size: 10px;
  }

  .act:disabled {
    opacity: 0.4;
  }

  .act:active:not(:disabled) {
    transform: scale(0.96);
  }

  /* Setor que enche enquanto o dedo segura o botão. */
  .takeoff {
    border-color: rgb(255 255 255 / 0.8);
    background:
      conic-gradient(rgb(255 255 255 / 0.35) calc(var(--p) * 1turn), transparent 0),
      rgb(0 0 0 / 0.55);
  }

  .land {
    border-color: var(--warn);
    color: var(--warn);
  }

  .follow.on,
  .gestures.on {
    border-color: #fff;
    background: rgb(255 255 255 / 0.85);
    color: #111;
  }

  .shutter {
    border-color: rgb(255 255 255 / 0.8);
  }

  .rec.recording {
    border-color: var(--danger);
    color: var(--hud);
  }

  .rec-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--danger);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
</style>
