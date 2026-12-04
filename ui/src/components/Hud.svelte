<script lang="ts">
  import { elapsed } from '../lib/clock.svelte';
  import { hold } from '../lib/commands.svelte';
  import { CONDITIONS } from '../lib/conditions';
  import { drone, isFlying, showLinkPanel } from '../lib/drone.svelte';
  import { groundSpeed, meters, num } from '../lib/format';
  import { platform } from '../lib/platform.svelte';
  import { safetyFromSettings, settings } from '../lib/settings.svelte';
  import { input } from '../input/mixer.svelte';
  import type { PlayerStats } from '../video/player';
  import { autopilot } from '../ai/autopilot.svelte';
  import { ai } from '../ai/engine.svelte';
  import { gestures } from '../ai/gestures.svelte';
  import Icon from './Icon.svelte';

  let { stats }: { stats: PlayerStats | null } = $props();

  const t = $derived(drone.telemetry);
  const roll = $derived(t?.roll_deg ?? 0);
  const pitch = $derived(t?.pitch_deg ?? 0);
  const yaw = $derived(t?.yaw_deg ?? 0);
  const flying = $derived(isFlying());
  const maxHeight = $derived(safetyFromSettings(settings).max_height_cm ?? 1000);
  const heightPct = $derived(Math.max(0, Math.min(100, ((t?.height_cm ?? 0) / maxHeight) * 100)));
  const climb = $derived(t?.speed_z === null || t?.speed_z === undefined ? null : -t.speed_z / 10);
  // Sem link e no ar: o painel de procura não cobre o vídeo, então o aviso fica aqui.
  const relinking = $derived(drone.conn === 'searching' && !showLinkPanel());

  // Fita de rumo: marcas a cada 15° ao redor do rumo atual.
  const ticks = $derived.by(() => {
    const out: { x: number; deg: number; major: boolean }[] = [];
    const start = Math.floor((yaw - 90) / 15) * 15;
    for (let d = start; d <= yaw + 90; d += 15) {
      out.push({ x: (d - yaw) * 2, deg: ((d % 360) + 360) % 360, major: d % 45 === 0 });
    }
    return out;
  });

  const stateLabel = $derived(drone.busy ?? (flying ? 'Flying' : 'Landed'));
</script>

<div class="hud" class:compact={platform.compact} aria-hidden="true">
  <div class="top">
    {#if drone.conn === 'connected' || relinking}
      <span class="tag state" class:air={flying} class:busy={!!drone.busy}>
        {#if drone.busy}<Icon name="refresh-ccw" size={13} class="spin" />{/if}
        {stateLabel}
      </span>
    {/if}
    {#if drone.recording}
      <span class="tag rec"><span class="dot"></span> REC <span class="num">{elapsed(drone.recording.since)}</span></span>
    {/if}
    {#if !input.focused}
      <span class="tag warn">
        <Icon name="pause" size={13} />
        {platform.mobile ? 'App in the background' : 'Window not focused'}: sticks centered, drone hovering
      </span>
    {/if}
    {#if relinking}
      <span class="tag danger">
        {#if drone.onDroneWifi}
          <Icon name="refresh-ccw" size={13} class="spin" /> Reconnecting… (attempt {drone.attempt})
        {:else}
          <Icon name="wifi-off" size={13} /> Drone Wi-Fi lost
        {/if}
      </span>
    {:else if drone.linkLost && drone.conn === 'connected'}
      <span class="tag danger"><Icon name="wifi-off" size={13} /> Drone signal lost</span>
    {/if}
    {#if autopilot.selecting}
      <span class="tag">
        <Icon name="scan-eye" size={13} /> Tap what to follow, or drag a box around it{platform.mobile ? '' : ' (F cancels)'}
      </span>
    {:else if autopilot.follow}
      {#if autopilot.lost}
        <span class="tag warn"><Icon name="scan-eye" size={13} /> Target lost ({autopilot.label}): hovering</span>
      {:else if !autopilot.active}
        <span class="tag"><Icon name="scan-eye" size={13} /> Target locked: {autopilot.label} · take off to follow</span>
      {:else}
        <span class="tag">
          <Icon name="scan-eye" size={13} /> Following: {autopilot.label}{autopilot.distanceM
            ? ` · ~${autopilot.distanceM.toFixed(1)} m`
            : ''}
        </span>
      {/if}
    {/if}
    {#if gestures.on}
      {#if gestures.countdown !== null}
        <span class="tag"><Icon name="camera" size={13} /> Photo in {gestures.countdown}</span>
      {:else if gestures.guiding}
        <span class="tag"><Icon name="hand" size={13} /> Hand: guiding</span>
      {:else if ai.hands === 'loading'}
        <span class="tag"><Icon name="hand" size={13} /> Gestures: loading…</span>
      {:else}
        <span class="tag">
          <Icon name="hand" size={13} />
          {platform.compact ? 'Gestures on' : 'Gestures: V = photo · palm = guide · fist = stop'}
        </span>
      {/if}
    {/if}
    {#each drone.conditions as c (c)}
      <span class="tag warn"><Icon name={CONDITIONS[c].icon} size={13} /> {CONDITIONS[c].label}</span>
    {/each}
    {#if settings.beginner}
      <span class="tag muted"><Icon name="shield" size={13} /> Beginner mode</span>
    {/if}
  </div>

  <!-- Instrumentos: escondidos enquanto o painel de procura está na tela. -->
  {#if !showLinkPanel()}
    <!-- Horizonte artificial -->
    <svg class="horizon" viewBox="-150 -100 300 200">
      <g transform="rotate({-roll}) translate(0 {pitch * 3})">
        <line x1="-140" x2="-40" y1="0" y2="0" />
        <line x1="40" x2="140" y1="0" y2="0" />
        {#each [-20, -10, 10, 20] as p (p)}
          <line class="minor" x1="-18" x2="18" y1={p * 3} y2={p * 3} />
        {/each}
      </g>
      <path class="aircraft" d="M -34 0 H -12 L 0 10 L 12 0 H 34" />
      <circle class="aircraft" r="2.5" />
    </svg>

    <!-- No desktop os valores ficam nas laterais; no celular, numa faixa em baixo. -->
    <div class="metrics">
      <div class="panel left">
        <div class="metric">
          <span class="k">Speed</span>
          <span class="v num">{groundSpeed(t?.speed_x ?? null, t?.speed_y ?? null)}</span>
          <span class="u">m/s</span>
        </div>
        <div class="metric small">
          <span class="k">Climb</span>
          <span class="v num">{num(climb, 1)}</span>
          <span class="u">m/s</span>
        </div>
      </div>

      <div class="panel right">
        <div class="alt-bar"><div class="alt-fill" style="height: {heightPct}%"></div></div>
        <div class="alt-values">
          <div class="metric">
            <span class="k">Alt</span>
            <span class="v num">{meters(t?.height_cm)}</span>
            <span class="u">m</span>
          </div>
          <div class="metric small">
            <span class="k">Max</span>
            <span class="v num">{(maxHeight / 100).toFixed(0)}</span>
            <span class="u">m</span>
          </div>
        </div>
      </div>
    </div>

    <div class="heading">
      <svg viewBox="-180 0 360 34">
        {#each ticks as tk (tk.x)}
          <line x1={tk.x} x2={tk.x} y1={tk.major ? 4 : 9} y2="16" class:major={tk.major} />
          {#if tk.major}<text x={tk.x} y="30">{tk.deg}</text>{/if}
        {/each}
        <path class="caret" d="M -5 0 L 5 0 L 0 6 Z" />
      </svg>
      <span class="yaw num">{num(yaw)}°</span>
    </div>
  {/if}

  {#if hold.takeoff > 0}
    <div class="hold">
      <svg viewBox="0 0 100 100" width="110" height="110">
        <circle cx="50" cy="50" r="44" class="track" />
        <circle cx="50" cy="50" r="44" class="fill" style="stroke-dashoffset: {276.5 * (1 - hold.takeoff)}" />
      </svg>
      <span>Hold to take off</span>
    </div>
  {/if}

  {#if gestures.countdown !== null}
    {#key gestures.countdown}
      <div class="countdown num">{gestures.countdown}</div>
    {/key}
  {/if}

  {#if stats && stats.decoded > 0}
    <div class="vstats num">{stats.width}×{stats.height} · {stats.fps} fps</div>
  {/if}
</div>

<style>
  .hud {
    position: absolute;
    inset: 0;
    pointer-events: none;
    color: var(--hud);
    text-shadow: var(--hud-shadow);
  }

  .top {
    position: absolute;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 6px;
    width: max-content;
    max-width: 90%;
  }

  /* Etiquetas retangulares com fundo escuro sólido, legíveis sobre qualquer vídeo. */
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: 3px;
    background: var(--hud-bg);
    color: var(--hud);
    font-size: 12px;
    font-weight: 500;
    text-shadow: none;
  }

  .tag.state {
    color: var(--hud-dim);
  }

  .tag.state.air {
    color: var(--ok);
  }

  .tag.state.busy {
    color: var(--hud);
  }

  .tag.warn {
    color: var(--warn);
  }

  .tag.danger,
  .tag.rec {
    color: var(--danger);
  }

  .tag.muted {
    color: var(--hud-dim);
  }

  .tag.rec .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--danger);
    animation: blink 1.2s ease-in-out infinite;
  }

  @keyframes blink {
    50% {
      opacity: 0.3;
    }
  }

  .horizon {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 300px;
    height: 200px;
    transform: translate(-50%, -50%);
    overflow: visible;
  }

  .horizon line {
    stroke: var(--hud-dim);
    stroke-width: 1.5;
    filter: drop-shadow(0 0 1px rgb(0 0 0 / 0.9));
  }

  .horizon line.minor {
    stroke-width: 1;
    opacity: 0.7;
  }

  .aircraft {
    fill: none;
    stroke: var(--hud);
    stroke-width: 2.5;
    stroke-linejoin: round;
    filter: drop-shadow(0 0 1.5px rgb(0 0 0 / 0.9));
  }

  circle.aircraft {
    fill: var(--hud);
  }

  .panel {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    gap: 10px;
  }

  .panel.left {
    left: 20px;
    flex-direction: column;
  }

  .panel.right {
    right: 20px;
  }

  .metric {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: 4px;
  }

  .metric .k {
    flex-basis: 100%;
    font-size: 11px;
    color: var(--hud-dim);
  }

  .metric .v {
    font-size: 24px;
    font-weight: 500;
    line-height: 1.05;
  }

  .metric .u {
    font-size: 12px;
    color: var(--hud-dim);
  }

  .metric.small .v {
    font-size: 16px;
  }

  .alt-values {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .alt-bar {
    position: relative;
    width: 3px;
    background: rgb(255 255 255 / 0.25);
    box-shadow: 0 0 2px rgb(0 0 0 / 0.8);
  }

  .alt-fill {
    position: absolute;
    bottom: 0;
    width: 100%;
    background: var(--hud);
    transition: height 0.2s;
  }

  .heading {
    position: absolute;
    bottom: 16px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .heading svg {
    width: 300px;
    height: 30px;
    overflow: hidden;
    filter: drop-shadow(0 0 1px rgb(0 0 0 / 0.9));
  }

  .heading line {
    stroke: var(--hud-dim);
    stroke-width: 1.2;
  }

  .heading line.major {
    stroke: var(--hud);
    stroke-width: 1.5;
  }

  .heading text {
    fill: var(--hud);
    font-family: var(--mono);
    font-size: 10px;
    text-anchor: middle;
  }

  .caret {
    fill: var(--hud);
  }

  .yaw {
    font-size: 13px;
  }

  .hold {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    font-weight: 500;
  }

  .hold .track {
    fill: rgb(0 0 0 / 0.45);
    stroke: rgb(255 255 255 / 0.2);
    stroke-width: 4;
  }

  .hold .fill {
    fill: none;
    stroke: var(--hud);
    stroke-width: 4;
    stroke-dasharray: 276.5;
    transform: rotate(-90deg);
    transform-origin: 50% 50%;
  }

  /* Contagem da foto pelo V: grande, para ser vista de longe. */
  .countdown {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    font-size: 120px;
    font-weight: 600;
    line-height: 1;
    color: #fff;
    animation: pop 1s ease-out;
  }

  @keyframes pop {
    from {
      opacity: 0.2;
      transform: translate(-50%, -50%) scale(1.3);
    }
    30% {
      opacity: 1;
      transform: translate(-50%, -50%) scale(1);
    }
  }

  .vstats {
    position: absolute;
    right: 16px;
    top: 14px;
    font-size: 11px;
    color: var(--hud-dim);
  }

  .metrics {
    display: contents;
  }

  /* Celular: menos ruído entre os sticks e os botões. */
  .compact .top {
    top: 8px;
    max-width: calc(100% - 180px);
    gap: 5px;
  }

  .compact .tag {
    padding: 3px 8px;
    font-size: 11px;
  }

  .compact .horizon {
    width: 180px;
    height: 120px;
  }

  .compact .metrics {
    position: absolute;
    left: 50%;
    bottom: calc(66px + var(--safe-bottom));
    transform: translateX(-50%);
    display: flex;
    gap: 22px;
  }

  .compact .panel {
    position: static;
    transform: none;
  }

  .compact .alt-bar,
  .compact .metric.small {
    display: none;
  }

  .compact .metric .v {
    font-size: 19px;
  }

  .compact .heading {
    bottom: calc(8px + var(--safe-bottom));
  }

  .compact .heading svg {
    width: 220px;
    height: 26px;
  }

  .compact .vstats {
    display: none;
  }
</style>
