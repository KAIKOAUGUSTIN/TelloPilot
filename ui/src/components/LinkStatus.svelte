<script lang="ts">
  // Painel sobre o vídeo enquanto não há link com o drone. Substitui a antiga
  // tela de conexão: o app procura o drone sozinho e conecta assim que o
  // aparelho entra no Wi-Fi dele.
  import { drone } from '../lib/drone.svelte';
  import { deviceWord, platform } from '../lib/platform.svelte';
  import { SIMULATOR_IP, settings } from '../lib/settings.svelte';
  import Icon from './Icon.svelte';

  let { onSettings, onLog }: { onSettings: () => void; onLog: () => void } = $props();

  /** Depois de algumas tentativas sem resposta, a lista do que conferir. */
  const STUCK_AFTER = 3;
  const simulator = $derived(settings.droneIp.trim() === SIMULATOR_IP);
  const stuck = $derived(drone.onDroneWifi && drone.attempt >= STUCK_AFTER);
</script>

<div class="panel" class:compact={platform.compact} role="status">
  {#if !drone.onDroneWifi}
    <div class="head">
      <Icon name="wifi-off" size={20} />
      <h2>Join the drone's Wi-Fi</h2>
    </div>
    <p>
      Turn the drone on and connect this {deviceWord()} to its <code>TELLO-XXXXXX</code> network. Tello Pilot connects
      by itself as soon as it's on that network.
    </p>
    {#if platform.os === 'android'}
      <p class="muted">If Android says the network has no internet, choose to stay connected.</p>
    {/if}
  {:else if !stuck}
    <div class="head">
      <Icon name="refresh-ccw" size={20} class="spin" />
      <h2>{drone.everConnected ? 'Reconnecting to the drone' : 'Connecting to the drone'}</h2>
    </div>
    <p class="muted">On the drone's network. Attempt <span class="num">{drone.attempt}</span>.</p>
  {:else}
    <div class="head warn">
      <Icon name="triangle-alert" size={20} />
      <h2>The drone isn't answering</h2>
    </div>
    <ul>
      <li>Is the drone on, with its light blinking yellow?</li>
      <li>Is the official Tello app closed{platform.mobile ? '' : ' on your phone'}?</li>
      {#if platform.os === 'ios'}
        <li>In Settings → Tello Pilot, is <b>Local Network</b> on?</li>
      {:else if platform.os === 'android'}
        <li>On Android 17 or newer: Settings → Apps → Tello Pilot → Permissions, is <b>Nearby devices</b> allowed?</li>
      {/if}
      {#if simulator}
        <li>Is the simulator running? <code>cargo run -p tello-sim</code></li>
      {/if}
    </ul>
    <p class="muted">Still trying (attempt <span class="num">{drone.attempt}</span>).</p>
  {/if}

  <div class="foot">
    <span class="muted">Drone address <span class="num">{settings.droneIp}</span>{simulator ? ' (simulator)' : ''}</span>
    <span class="links">
      <button class="link" onclick={onSettings}>Settings</button>
      <button class="link" onclick={onLog}>Log</button>
    </span>
  </div>
</div>

<style>
  .panel {
    position: absolute;
    z-index: 2;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: min(440px, calc(100% - 32px));
    padding: 18px 20px 14px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: var(--bg-2);
    color: var(--text-2);
  }

  /* Celular: acima dos sticks, que ficam nos cantos de baixo. */
  .panel.compact {
    top: calc(50% - 30px);
    width: min(420px, calc(100% - 2 * 190px));
    min-width: 280px;
    padding: 14px 16px 12px;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--text);
  }

  .head.warn {
    color: var(--warn);
  }

  h2 {
    margin: 0;
    color: var(--text);
    font-size: 16px;
    font-weight: 600;
  }

  p {
    margin: 0;
  }

  .muted {
    color: var(--muted);
    font-size: 13px;
  }

  ul {
    margin: 0;
    padding-left: 18px;
    font-size: 13px;
    line-height: 1.5;
  }

  b {
    color: var(--text);
    font-weight: 600;
  }

  code {
    font-family: var(--mono);
    font-size: 0.92em;
    color: var(--text);
    white-space: nowrap;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 4px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
  }

  .links {
    display: flex;
    gap: 14px;
  }

  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font-size: 13px;
    font-weight: 500;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
</style>
