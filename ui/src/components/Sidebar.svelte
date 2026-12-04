<script lang="ts">
  import {
    beginTakeoffHold,
    endTakeoffHold,
    hold,
    hover,
    land,
    palmLand,
    photo,
    throwAndGo,
    toggleFastMode,
    toggleRecording,
    toggleVideo,
  } from '../lib/commands.svelte';
  import { elapsed } from '../lib/clock.svelte';
  import { applySafety, backendRef, drone, isFlying, run } from '../lib/drone.svelte';
  import { mediaHint, platform } from '../lib/platform.svelte';
  import { BEGINNER, saveSettings, settings } from '../lib/settings.svelte';
  import type { SmartVideo } from '../lib/types';
  import { autopilot, toggleFollow } from '../ai/autopilot.svelte';
  import { gestures, toggleGestures } from '../ai/gestures.svelte';
  import FlipPad from './FlipPad.svelte';
  import Icon from './Icon.svelte';

  const online = $derived(drone.conn === 'connected');
  const flying = $derived(isFlying());
  const busy = $derived(!!drone.busy);
  let bounce = $state(false);

  function holdKey(e: KeyboardEvent, start: boolean) {
    if (e.key !== 'Enter') return;
    e.preventDefault();
    if (start && !e.repeat) beginTakeoffHold();
    if (!start) endTakeoffHold();
  }

  function shot(mode: SmartVideo) {
    void run({ type: 'smart_video', mode });
  }

  async function toggleBounce() {
    if (await run({ type: 'bounce', on: !bounce }, null)) bounce = !bounce;
  }

  function toggleBeginner() {
    settings.beginner = !settings.beginner;
    saveSettings();
    applySafety();
  }
</script>

<aside class="side">
  <section>
    <h2 class="label">Flight</h2>
    {#if flying}
      <button class="btn big land" disabled={!online || busy} onclick={land}>
        <Icon name="plane-landing" size={18} /> Land
      </button>
    {:else}
      <button
        class="btn big takeoff"
        disabled={!online || busy}
        onpointerdown={beginTakeoffHold}
        onpointerup={endTakeoffHold}
        onpointerleave={endTakeoffHold}
        onpointercancel={endTakeoffHold}
        onkeydown={(e) => holdKey(e, true)}
        onkeyup={(e) => holdKey(e, false)}
        title="Hold for 1 second (T on the keyboard · Menu on the controller)"
      >
        <span class="fill" style="width: {hold.takeoff * 100}%"></span>
        <span class="content"><Icon name="plane-takeoff" size={18} /> Hold to take off</span>
      </button>
    {/if}
    <div class="row">
      <button class="btn" disabled={!online || !flying} onclick={hover} title="Stop and hover in place (Space · B)">
        <Icon name="pause" size={16} /> Hover
      </button>
      {#if flying}
        <button class="btn" disabled={!online || busy} title="RB on the controller" onclick={palmLand}>
          <Icon name="hand" size={16} /> Palm land
        </button>
      {:else}
        <button class="btn" disabled={!online || busy} title="Toss the drone to take off (RB on the controller)" onclick={throwAndGo}>
          <Icon name="rocket" size={16} /> Throw & Go
        </button>
      {/if}
    </div>
    {#if settings.aiEnabled}
      <div class="row">
        <button
          class="btn"
          class:on={autopilot.follow || autopilot.selecting}
          disabled={!drone.videoOn && !autopilot.follow}
          onclick={toggleFollow}
          title="Pick a person, a car or anything in the picture for the drone to follow (F). Touching any control gives you back control."
        >
          <Icon name="scan-eye" size={16} />
          {autopilot.follow ? 'Stop following' : autopilot.selecting ? 'Cancel' : 'Follow'}
        </button>
        <button
          class="btn"
          class:on={gestures.on}
          disabled={!drone.videoOn && !gestures.on}
          onclick={toggleGestures}
          title="V sign: photo in 3 s. Open palm: guide the drone in the air. Fist: stop everything (G)."
        >
          <Icon name="hand" size={16} />
          {gestures.on ? 'Gestures on' : 'Gestures'}
        </button>
      </div>
    {/if}
  </section>

  <section>
    <h2 class="label">Flips</h2>
    <FlipPad />
  </section>

  <section>
    <h2 class="label">EZ Shots</h2>
    <div class="grid3">
      <button class="btn tile" disabled={!online || !flying} title="Spin 360°" onclick={() => shot('spin360')}>
        <Icon name="rotate-cw" size={17} /> 360°
      </button>
      <button class="btn tile" disabled={!online || !flying} title="Fly in a circle" onclick={() => shot('circle')}>
        <Icon name="orbit" size={17} /> Circle
      </button>
      <button class="btn tile" disabled={!online || !flying} title="Climb and fly away" onclick={() => shot('up_and_away')}>
        <Icon name="arrow-up-right" size={17} /> Up & Away
      </button>
    </div>
    <button class="toggle" disabled={!online} title="Bobs up and down by itself" onclick={toggleBounce}>
      <span>Bounce mode</span>
      <span class="switch" class:on={bounce}></span>
    </button>
  </section>

  <section>
    <h2 class="label">Camera</h2>
    <div class="row">
      <button class="btn" disabled={!online} onclick={photo} title="P on the keyboard · A on the controller">
        <Icon name="camera" size={16} /> Photo
      </button>
      <button
        class="btn rec"
        class:recording={!!drone.recording}
        disabled={!online && !drone.recording}
        onclick={toggleRecording}
        title="Records the video as MP4 (R · X on the controller)"
      >
        {#if drone.recording}
          <span class="rec-dot"></span> <span class="num">{elapsed(drone.recording.since)}</span>
        {:else}
          <Icon name="circle-dot" size={16} /> Record
        {/if}
      </button>
    </div>
    <div class="row">
      <button class="btn" class:on={drone.videoOn} disabled={!online} onclick={toggleVideo}>
        <Icon name="video" size={16} /> {drone.videoOn ? 'Video on' : 'Video off'}
      </button>
      {#if !platform.mobile}
        <button class="btn icon" title="Open the photos folder" aria-label="Open the photos folder" onclick={() => backendRef()?.openFolder('photos')}>
          <Icon name="camera" size={16} />
        </button>
        <button class="btn icon" title="Open the videos folder" aria-label="Open the videos folder" onclick={() => backendRef()?.openFolder('videos')}>
          <Icon name="folder-open" size={16} />
        </button>
      {/if}
    </div>
    <p class="hint">
      {#if platform.mobile}<Icon name="folder-open" size={14} /> {mediaHint()}{:else}Photos are 5 MP, straight from the drone's camera.{/if}
    </p>
  </section>

  <section>
    <h2 class="label">Speed</h2>
    <button class="toggle" onclick={toggleBeginner}>
      <span>
        Beginner mode
        <small>
          {settings.beginner
            ? `${BEGINNER.stickLimit * 100}% · up to ${BEGINNER.maxHeightCm / 100} m`
            : `${settings.stickLimitPct}% · up to ${settings.maxHeightM} m`}
        </small>
      </span>
      <span class="switch" class:on={settings.beginner}></span>
    </button>
    <button class="toggle" disabled={!online} title="Y on the controller" onclick={toggleFastMode}>
      <span>Fast mode <small>more sensitive sticks</small></span>
      <span class="switch" class:on={drone.telemetry?.fast_mode === true}></span>
    </button>
  </section>
</aside>

<style>
  .side {
    display: flex;
    flex-direction: column;
    padding: 4px 14px 14px;
    border-left: 1px solid var(--border);
    background: var(--bg-2);
    overflow-y: auto;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 0 14px;
    border-bottom: 1px solid var(--border);
  }

  section:last-child {
    border-bottom: 0;
  }

  h2 {
    margin: 0;
  }

  .big {
    position: relative;
    min-height: 46px;
    font-size: 14px;
    overflow: hidden;
  }

  .takeoff {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    touch-action: none;
  }

  .takeoff:hover:not(:disabled) {
    background: #fff;
  }

  /* Progresso do "segure": uma faixa escura que cresce da esquerda. */
  .takeoff .fill {
    position: absolute;
    inset: 0 auto 0 0;
    background: rgb(0 0 0 / 0.22);
  }

  .takeoff .content {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .land {
    border-color: var(--warn);
    background: transparent;
    color: var(--warn);
    font-weight: 600;
  }

  .row {
    display: flex;
    gap: 8px;
  }

  .row .btn {
    flex: 1;
    padding: 0 8px;
    font-size: 13px;
  }

  .row .btn.icon {
    flex: 0 0 36px;
  }

  .btn.on {
    border-color: var(--accent);
    color: var(--text);
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  .btn.rec.recording {
    border-color: var(--danger);
    color: var(--danger);
  }

  .rec-dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--danger);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }

  .hint {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .grid3 {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .tile {
    flex-direction: column;
    gap: 3px;
    min-height: 56px;
    padding: 6px 4px;
    font-size: 12px;
  }

  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    text-align: left;
    font-weight: 500;
    cursor: pointer;
  }

  .toggle:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .toggle small {
    display: block;
    color: var(--muted);
    font-size: 12px;
    font-weight: 400;
  }

  .switch {
    position: relative;
    flex: none;
    width: 32px;
    height: 18px;
    border: 1px solid var(--border-strong);
    border-radius: 9px;
    background: var(--surface-3);
    transition: background 0.12s;
  }

  .switch::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--text-2);
    transition: transform 0.12s;
  }

  .switch.on {
    border-color: var(--accent);
    background: var(--accent);
  }

  .switch.on::after {
    background: var(--on-accent);
    transform: translateX(14px);
  }
</style>
