<script lang="ts">
  import { emergency } from '../lib/commands.svelte';
  import { drone } from '../lib/drone.svelte';
  import { duration, num } from '../lib/format';
  import type { IconName } from '../lib/icons';
  import { platform } from '../lib/platform.svelte';
  import { input } from '../input/mixer.svelte';
  import Icon from './Icon.svelte';

  let {
    onSettings,
    onLog,
    logOpen,
    onMenu,
    menuOpen = false,
  }: { onSettings: () => void; onLog: () => void; logOpen: boolean; onMenu?: () => void; menuOpen?: boolean } = $props();

  const connected = $derived(drone.conn === 'connected');
  const t = $derived(connected ? drone.telemetry : null);
  const battery = $derived(t?.battery ?? null);
  const batteryLevel = $derived(battery === null ? '' : battery <= 15 ? 'crit' : battery <= 30 ? 'low' : '');
  const status = $derived(
    connected
      ? drone.linkLost
        ? { text: 'Signal lost', tone: 'warn' }
        : { text: 'Connected', tone: 'ok' }
      : drone.everConnected
        ? { text: 'Reconnecting', tone: 'danger' }
        : { text: drone.onDroneWifi ? 'Connecting' : 'No drone', tone: 'idle' },
  );
  const sourceIcon: IconName = $derived(
    input.source === 'ai'
      ? 'scan-eye'
      : input.source === 'gamepad'
        ? 'gamepad-2'
        : input.source === 'keyboard'
          ? 'keyboard'
          : 'mouse',
  );
  const sourceLabel = $derived(
    input.source === 'ai'
      ? 'AI'
      : input.source === 'gamepad'
        ? (input.gamepad ?? 'Controller')
        : input.source === 'keyboard'
          ? 'Keyboard'
          : input.gamepad
            ? `Mouse · ${input.gamepad}`
            : 'Mouse',
  );
</script>

<header class="bar" class:compact={platform.compact}>
  <span class="name">Tello Pilot</span>

  <span class="status {status.tone}">
    <span class="dot"></span>
    <span class="status-text">{status.text}</span>
  </span>

  <div class="readouts">
    <span class="ro {batteryLevel}" title="Battery">
      <span class="k">Bat</span>
      <span class="v num">{battery === null ? '—' : `${battery}%`}</span>
    </span>
    <span class="ro" title="Wi-Fi signal">
      <span class="k">Wi-Fi</span>
      <span class="v num">{num(t?.wifi_strength)}</span>
    </span>
    <span class="ro" title="Motor time">
      <span class="k">Time</span>
      <span class="v num">{duration(t?.flight_time_s)}</span>
    </span>
  </div>

  <div class="spacer"></div>

  <span class="source" title="Active input">
    <Icon name={sourceIcon} size={15} />
    <span class="source-name">{sourceLabel}</span>
  </span>

  {#if platform.compact && onMenu}
    <button class="icon-btn" class:active={menuOpen} title="Commands" aria-label="Commands" onclick={onMenu}>
      <Icon name="menu" />
    </button>
  {/if}
  <button class="icon-btn" class:active={logOpen} title="Log" aria-label="Log" onclick={onLog}>
    <Icon name="bug" />
  </button>
  <button class="icon-btn" title="Settings" aria-label="Settings" onclick={onSettings}>
    <Icon name="settings" />
  </button>
  <button class="btn danger emergency" title="Cuts the motors (Esc twice · View + Menu)" onclick={emergency}>
    <Icon name="octagon-alert" size={17} />
    <span>Emergency</span>
  </button>
</header>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 14px;
    height: calc(52px + var(--safe-top));
    padding: var(--safe-top) calc(10px + var(--safe-right)) 0 calc(16px + var(--safe-left));
    border-bottom: 1px solid var(--border);
    background: var(--bg-2);
  }

  .name {
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 7px;
    padding-left: 14px;
    border-left: 1px solid var(--border);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
  }

  .dot {
    width: 8px;
    height: 8px;
    background: var(--muted);
  }

  .status.ok .dot {
    background: var(--ok);
  }

  .status.warn .dot {
    background: var(--warn);
  }

  .status.danger .dot {
    background: var(--danger);
    animation: blink 1s steps(2) infinite;
  }

  .status.idle {
    color: var(--text-2);
  }

  .readouts {
    display: flex;
  }

  .ro {
    display: flex;
    align-items: baseline;
    gap: 6px;
    padding: 0 12px;
    border-left: 1px solid var(--border);
    white-space: nowrap;
  }

  .ro .k {
    color: var(--muted);
    font-size: 12px;
  }

  .ro .v {
    color: var(--text);
    font-size: 13px;
  }

  .ro.low .v {
    color: var(--warn);
  }

  .ro.crit .v {
    color: var(--danger);
    font-weight: 600;
  }

  .spacer {
    flex: 1;
  }

  .source {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 240px;
    color: var(--muted);
    font-size: 13px;
  }

  .source-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .emergency {
    margin-left: 4px;
  }

  @keyframes blink {
    50% {
      opacity: 0.25;
    }
  }

  @media (max-width: 1180px) {
    .source {
      display: none;
    }
  }

  /* Celular: só o essencial, e emergência só com o ícone. */
  .bar.compact {
    gap: 8px;
    height: calc(46px + var(--safe-top));
    padding-left: calc(12px + var(--safe-left));
    padding-right: calc(8px + var(--safe-right));
  }

  .compact .name,
  .compact .source,
  .compact .emergency span {
    display: none;
  }

  .compact .status {
    padding-left: 0;
    border-left: 0;
  }

  .compact .ro {
    padding: 0 8px;
  }

  .compact .ro .k {
    font-size: 11px;
  }

  .compact .emergency {
    min-height: 34px;
    padding: 0 10px;
  }

  @media (max-width: 560px) {
    .compact .status-text,
    .compact .ro:nth-child(n + 2) {
      display: none;
    }
  }
</style>
