<script lang="ts">
  import {
    applySafety,
    applyVideo,
    calibrateCog,
    COG_MAX_HEIGHT_CM,
    drone,
    isFlying,
    run,
    startSession,
  } from '../lib/drone.svelte';
  import { mbps } from '../lib/format';
  import { platform } from '../lib/platform.svelte';
  import { DRONE_IP, resetSettings, saveSettings, settings, SIMULATOR_IP } from '../lib/settings.svelte';
  import { input } from '../input/mixer.svelte';
  import { ai } from '../ai/engine.svelte';
  import Icon from './Icon.svelte';

  let { open = $bindable(false) }: { open?: boolean } = $props();
  // O WebView do Android não tem a Gamepad API; no iOS o controle funciona.
  const noGamepad = $derived(platform.os === 'android' && !input.gamepad);
  const online = $derived(drone.conn === 'connected');

  function changed() {
    saveSettings();
    applySafety();
  }

  // Endereço do drone: editado aqui e aplicado ao confirmar (reinicia a sessão).
  const IPV4 = /^(25[0-5]|2[0-4]\d|1?\d?\d)(\.(25[0-5]|2[0-4]\d|1?\d?\d)){3}$/;
  let address = $state(settings.droneIp);
  const addressValid = $derived(IPV4.test(address.trim()));
  const addressDirty = $derived(address.trim() !== settings.droneIp);

  function useAddress(ip: string) {
    address = ip;
    applyAddress();
  }

  function applyAddress() {
    const ip = address.trim();
    if (!IPV4.test(ip) || ip === settings.droneIp) return;
    if (isFlying() && !confirm('The drone is flying. Changing the address drops the link and it lands by itself after ~15 s. Continue?')) {
      address = settings.droneIp;
      return;
    }
    settings.droneIp = ip;
    saveSettings();
    void startSession();
  }

  const adaptive = $derived(settings.adaptiveVideo);

  function videoChanged() {
    if (settings.adaptiveVideo && settings.videoLevel === 0) settings.videoLevel = 4;
    saveSettings();
    applyVideo();
  }

  const calibration = $derived(drone.calibration);
  const calibrating = $derived(calibration?.state === 'running');
  const flying = $derived(isFlying());

  function calibrate() {
    if (!confirm("Take the propellers off first: you'll turn the drone around by hand. Continue?")) return;
    void run({ type: 'calibrate_imu' }, null);
  }

  // Calibração do centro de massa: o núcleo confere de novo antes de enviar.
  const height = $derived(drone.telemetry?.height_cm ?? null);
  const cogBlocker = $derived(
    !online
      ? 'Not connected'
      : !flying
        ? 'Take off to calibrate'
        : height === null || height > COG_MAX_HEIGHT_CM
          ? 'Come down below 1.5 m'
          : drone.busy
            ? 'Wait'
            : null,
  );

  function toggleAi(e: Event & { currentTarget: HTMLInputElement }) {
    const on = e.currentTarget.checked;
    if (on && !settings.aiAcknowledged) {
      const ok = confirm(
        'AI is experimental: it recognizes and follows people, cars and other things in the video, on this device and without internet. It can make mistakes. ' +
          'Always stay in control and, if anything looks wrong, stop the drone (hover) or use the emergency stop. Continue?',
      );
      if (!ok) return void (e.currentTarget.checked = false);
      settings.aiAcknowledged = true;
    }
    settings.aiEnabled = on;
    saveSettings();
  }

  const aiStatus = $derived(
    ai.status === 'loading'
      ? 'Loading the model…'
      : ai.status === 'error'
        ? `Not working: ${ai.error}`
        : ai.status === 'ready'
          ? ai.hz > 0
            ? `Ready · ${ai.delegate} · ${ai.hz} analyses/s · ${ai.ms} ms`
            : `Ready · ${ai.delegate} · waiting for video`
          : '',
  );

  const bars = $derived([
    ['Yaw', input.sticks.yaw],
    ['Altitude', input.sticks.throttle],
    ['Sideways', input.sticks.roll],
    ['Forward', input.sticks.pitch],
  ] as const);
</script>

{#if open}
  <div class="scrim" role="presentation" onclick={() => (open = false)}></div>
  <div class="drawer" class:compact={platform.compact} role="dialog" aria-label="Settings">
    <header>
      <h2>Settings</h2>
      <button class="icon-btn" aria-label="Close" onclick={() => (open = false)}><Icon name="x" /></button>
    </header>

    <div class="body">
      <section>
        <h3 class="label"><Icon name="wifi" size={14} /> Connection</h3>
        <span class="muted">
          Tello Pilot connects by itself as soon as this {platform.mobile ? 'phone' : 'computer'} joins the drone's
          Wi-Fi. The address only changes for the simulator.
        </span>
        <form
          class="address"
          onsubmit={(e) => {
            e.preventDefault();
            applyAddress();
          }}
        >
          <label for="drone-ip">Drone address</label>
          <input id="drone-ip" class:invalid={!addressValid} bind:value={address} spellcheck="false" autocomplete="off" />
          <button class="btn" type="submit" disabled={!addressValid || !addressDirty}>Apply</button>
        </form>
        {#if settings.droneIp === SIMULATOR_IP}
          <button class="link" onclick={() => useAddress(DRONE_IP)}>Use the real drone ({DRONE_IP})</button>
        {:else}
          <button class="link" onclick={() => useAddress(SIMULATOR_IP)}>Use the simulator ({SIMULATOR_IP})</button>
        {/if}
      </section>

      <section>
        <h3 class="label"><Icon name="shield" size={14} /> Safety</h3>
        <label class="row">
          <span>Beginner mode <small>sticks at 40% and a 3 m height limit</small></span>
          <input type="checkbox" bind:checked={settings.beginner} onchange={changed} />
        </label>
        <label class="slider" class:disabled={settings.beginner}>
          <span>Stick limit <b class="num">{settings.stickLimitPct}%</b></span>
          <input type="range" min="20" max="100" step="5" bind:value={settings.stickLimitPct} disabled={settings.beginner} onchange={changed} />
        </label>
        <label class="slider" class:disabled={settings.beginner}>
          <span>Max height <b class="num">{settings.maxHeightM} m</b></span>
          <input type="range" min="1" max="30" step="1" bind:value={settings.maxHeightM} disabled={settings.beginner} onchange={changed} />
        </label>
        <label class="slider">
          <span>Auto land at battery <b class="num">{settings.autoLandBattery > 0 ? `${settings.autoLandBattery}%` : 'off'}</b></span>
          <input type="range" min="0" max="30" step="1" bind:value={settings.autoLandBattery} onchange={changed} />
        </label>
      </section>

      <section>
        <h3 class="label"><Icon name="gamepad-2" size={14} /> Controls</h3>
        <div class="row">
          <span>Stick mode <small>{settings.stickMode === 2 ? 'left: altitude and yaw' : 'left: forward and yaw'}</small></span>
          <div class="seg">
            {#each [1, 2] as m (m)}
              <button class:sel={settings.stickMode === m} onclick={() => ((settings.stickMode = m as 1 | 2), changed())}>Mode {m}</button>
            {/each}
          </div>
        </div>
        <label class="slider">
          <span>Dead zone <b class="num">{Math.round(settings.deadzone * 100)}%</b></span>
          <input type="range" min="0" max="0.3" step="0.01" bind:value={settings.deadzone} onchange={changed} />
        </label>
        <label class="slider">
          <span>Expo (softer around center) <b class="num">{Math.round(settings.expo * 100)}%</b></span>
          <input type="range" min="0" max="0.8" step="0.05" bind:value={settings.expo} onchange={changed} />
        </label>
        <label class="row">
          <span>Invert forward/back</span>
          <input type="checkbox" bind:checked={settings.invertPitch} onchange={changed} />
        </label>
        {#if !noGamepad}
          <label class="row">
            <span>Controller vibration</span>
            <input type="checkbox" bind:checked={settings.rumble} onchange={changed} />
          </label>
        {/if}
        <label class="row">
          <span>Show on-screen sticks</span>
          <input type="checkbox" bind:checked={settings.showSticks} onchange={changed} />
        </label>
        <div class="monitor">
          <span class="muted">
            {input.gamepad
              ? `Controller: ${input.gamepad}`
              : noGamepad
                ? "Xbox controllers don't work on Android yet: use the on-screen sticks"
                : 'No controller detected — press a button on the controller'}
          </span>
          {#each bars as [name, v] (name)}
            <div class="bar">
              <span>{name}</span>
              <div class="track"><div class="val" style="left: {50 + Math.min(0, v) * 50}%; width: {Math.abs(v) * 50}%"></div></div>
              <span class="num">{Math.round(v * 100)}</span>
            </div>
          {/each}
        </div>
      </section>

      <section>
        <h3 class="label"><Icon name="video" size={14} /> Video</h3>
        <label class="row">
          <span>Start video on connect</span>
          <input type="checkbox" bind:checked={settings.autoStartVideo} onchange={changed} />
        </label>
        <label class="row">
          <span>Adjust quality automatically <small>lowers the bitrate when Wi-Fi drops packets</small></span>
          <input type="checkbox" bind:checked={settings.adaptiveVideo} onchange={videoChanged} />
        </label>
        <div class="row">
          <span>{adaptive ? 'Max quality' : 'Video bitrate'}</span>
          <select bind:value={settings.videoLevel} onchange={videoChanged}>
            {#if !adaptive}<option value={0}>Automatic (drone)</option>{/if}
            {#each [1, 2, 3, 4, 5] as level (level)}<option value={level}>{mbps(level)}</option>{/each}
          </select>
        </div>
        {#if drone.video}
          <span class="muted num">
            Now: {drone.video.fps} fps · {(drone.video.kbps / 1000).toFixed(1)} Mbps
            {#if drone.video.loss_pct !== null}· {Math.round(drone.video.loss_pct)}% loss{/if}
            {#if drone.video.level !== null}· cap {mbps(drone.video.level)}{/if}
          </span>
        {/if}
      </section>

      <section>
        <h3 class="label"><Icon name="scan-eye" size={14} /> AI <span class="tag">Experimental</span></h3>
        <label class="row">
          <span>Enable AI <small>recognizes and follows people, cars and other things in the video, on this device and without internet</small></span>
          <input type="checkbox" checked={settings.aiEnabled} onchange={toggleAi} />
        </label>
        {#if settings.aiEnabled}
          <span class="ai-status" class:ready={ai.status === 'ready'} class:failed={ai.status === 'error'}>{aiStatus}</span>
        {/if}
        <span class="muted">
          Tap Follow (F) and pick a gray box, or drag around anything. Works best in good light with targets that move
          slowly.
        </span>
        <span class="muted">
          Gestures (G), facing the drone from about 2–3 m: a <b>V sign</b> takes a photo in 3 s; an <b>open palm</b>
          guides the drone in the air (raise, lower or move your hand sideways and it follows; bring your hand back to
          where it started to stop); a <b>fist</b> stops everything.
        </span>
      </section>

      <section>
        <h3 class="label"><Icon name="rotate-3d" size={14} /> IMU calibration</h3>
        <span class="muted">Use it if the drone drifts even in good light without wind, or after a crash.</span>
        <ol class="steps">
          <li>Take the propellers off and leave the drone on, on a flat surface.</li>
          <li>Tap <b>Calibrate</b>.</li>
          <li>
            Turn the drone through the 6 positions: level, upside down, on each side, and nose up and nose down. Hold
            each one still until the counter moves on.
          </li>
          <li>When it's done, turn the drone off and on.</li>
        </ol>
        {#if calibration}
          <div class="calib" class:done={calibration.state === 'done'} class:failed={calibration.state === 'timed_out'}>
            <div class="progress"><span style="width: {calibration.progress}%"></span></div>
            <span>
              {#if calibration.state === 'running'}
                Positions: {calibration.steps}/6 · {calibration.progress}%
              {:else if calibration.state === 'done'}
                Done. Turn the drone off and on to apply it.
              {:else}
                It didn't finish. Turn the drone off and on and try again.
              {/if}
            </span>
          </div>
        {/if}
        <button class="btn" disabled={!online || calibrating || flying} onclick={calibrate}>
          <Icon name="rotate-3d" size={16} />
          {!online ? 'Not connected' : calibrating ? 'Calibrating…' : flying ? 'Land to calibrate' : 'Calibrate'}
        </button>
      </section>

      <section>
        <h3 class="label">
          <Icon name="crosshair" size={14} /> Center of gravity <span class="tag">Experimental</span>
        </h3>
        <span class="muted">
          For a drone that always pulls to the same side while hovering, even with the IMU calibrated. The manufacturer
          doesn't document this command: do it indoors, with room around the drone and a finger on Emergency.
        </span>
        <ol class="steps">
          <li>Take off and let the drone hover below 1.5 m, away from walls.</li>
          <li>Let go of the sticks and tap <b>Calibrate center of gravity</b>.</li>
          <li>Don't touch the sticks for a few seconds. If the drone moves oddly, land or use Emergency.</li>
        </ol>
        <button class="btn" disabled={cogBlocker !== null} onclick={() => void calibrateCog()}>
          <Icon name="crosshair" size={16} />
          {cogBlocker ?? 'Calibrate center of gravity'}
        </button>
      </section>

      <!-- No Android não há teclado nem controle: só os sticks na tela. -->
      {#if !noGamepad}
        <section>
          <h3 class="label"><Icon name="keyboard" size={14} /> Shortcuts</h3>
          {#if !platform.mobile}
            <dl class="keys">
              <dt>W / S · A / D</dt><dd>Up/down · turn</dd>
              <dt>Arrows</dt><dd>Forward/back · sideways</dd>
              <dt>T (hold)</dt><dd>Take off</dd>
              <dt>L</dt><dd>Land</dd>
              <dt>Space</dt><dd>Hover</dd>
              <dt>P · R</dt><dd>Photo · record video</dd>
              {#if settings.aiEnabled}
                <dt>F</dt><dd>Follow (AI): pick a target, or stop</dd>
                <dt>G</dt><dd>Gestures (AI): on or off</dd>
              {/if}
              <dt>Esc Esc</dt><dd>Emergency stop</dd>
            </dl>
          {/if}
          <dl class="keys">
            <dt>Menu (hold)</dt><dd>Take off · in the air: land</dd>
            <dt>View + Menu</dt><dd>Emergency stop</dd>
            <dt>A · X</dt><dd>Photo · record video</dd>
            <dt>B · Y</dt><dd>Hover · fast mode</dd>
            <dt>LB + D-pad</dt><dd>Flips (two directions = diagonal)</dd>
            <dt>RB</dt><dd>Throw & Go · in the air: palm landing</dd>
          </dl>
        </section>
      {/if}

      <section class="about">
        <span class="muted">Tello Pilot {__APP_VERSION__} · GPL-3.0 · Lucide icons (ISC) · MediaPipe (Apache-2.0)</span>
        <button class="btn ghost" onclick={() => (resetSettings(), applySafety())}>Restore defaults</button>
      </section>
    </div>
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgb(0 0 0 / 0.45);
  }

  .drawer {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 41;
    display: flex;
    flex-direction: column;
    width: min(420px, 100%);
    border-left: 1px solid var(--border-strong);
    background: var(--bg-2);
    box-shadow: var(--shadow);
    animation: slide 0.15s ease-out;
  }

  .drawer.compact {
    width: 100%;
    padding: var(--safe-top) var(--safe-right) var(--safe-bottom) var(--safe-left);
    border-left: 0;
  }

  @keyframes slide {
    from {
      transform: translateX(24px);
      opacity: 0;
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px;
    border-bottom: 1px solid var(--border);
  }

  h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .body {
    flex: 1;
    overflow-y: auto;
    padding: 6px 16px 20px;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 0;
    border-bottom: 1px solid var(--border);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-weight: 500;
  }

  small {
    display: block;
    color: var(--muted);
    font-size: 12px;
    font-weight: 500;
  }

  .slider {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-weight: 500;
  }

  .slider span {
    display: flex;
    justify-content: space-between;
  }

  .slider b {
    color: var(--text);
    font-weight: 500;
  }

  .slider.disabled {
    opacity: 0.45;
  }

  input[type='range'] {
    accent-color: var(--accent);
  }

  input[type='checkbox'] {
    width: 18px;
    height: 18px;
    accent-color: var(--accent);
  }

  select {
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
  }

  .seg {
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .seg button {
    padding: 5px 12px;
    border: 0;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
  }

  .seg button + button {
    border-left: 1px solid var(--border-strong);
  }

  .seg button.sel {
    background: var(--accent);
    color: var(--on-accent);
  }

  .monitor {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--surface);
  }

  .muted {
    color: var(--muted);
    font-size: 12px;
  }

  .tag {
    padding: 0 5px;
    border: 1px solid var(--border-strong);
    border-radius: 3px;
    color: var(--warn);
    font-size: 11px;
    font-weight: 500;
  }

  .ai-status {
    color: var(--text-2);
    font-size: 13px;
    font-weight: 500;
  }

  .ai-status.ready {
    color: var(--ok);
  }

  .ai-status.failed {
    color: var(--warn);
  }

  .steps {
    margin: 0;
    padding-left: 20px;
    color: var(--text-2);
    font-size: 13px;
    line-height: 1.45;
  }

  .calib {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
    font-weight: 500;
  }

  .calib.done {
    color: var(--ok);
  }

  .calib.failed {
    color: var(--warn);
  }

  .progress {
    height: 4px;
    border-radius: 2px;
    background: var(--surface-3);
    overflow: hidden;
  }

  .progress span {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 0.3s;
  }

  .calib.done .progress span {
    background: var(--ok);
  }

  .bar {
    display: grid;
    grid-template-columns: 54px 1fr 34px;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--text-2);
  }

  .bar .num {
    text-align: right;
  }

  .track {
    position: relative;
    height: 6px;
    border-radius: 3px;
    background: var(--surface-3);
  }

  .track::after {
    content: '';
    position: absolute;
    left: 50%;
    top: -2px;
    width: 1px;
    height: 10px;
    background: var(--border-strong);
  }

  .val {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: 3px;
    background: var(--accent);
  }

  .keys {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 14px;
    margin: 0;
    font-size: 13px;
  }

  dt {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--text);
  }

  dd {
    margin: 0;
    color: var(--text-2);
  }

  .about {
    border-bottom: 0;
  }

  .address {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 8px;
    font-weight: 500;
  }

  .address input {
    min-width: 0;
    min-height: 34px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font-family: var(--mono);
    user-select: text;
  }

  .address input:focus {
    outline: none;
    border-color: var(--accent);
  }

  .address input.invalid {
    border-color: var(--danger);
  }

  .link {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font-size: 13px;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
</style>
