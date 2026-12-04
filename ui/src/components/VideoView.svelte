<script lang="ts">
  import { onMount } from 'svelte';

  import { analyzeFrame } from '../ai/engine.svelte';
  import { drone, initDrone, startVideo } from '../lib/drone.svelte';
  import { platform } from '../lib/platform.svelte';
  import { H264Player, type PlayerStats } from '../video/player';
  import Icon from './Icon.svelte';

  let { stats = $bindable(null) }: { stats?: PlayerStats | null } = $props();

  let canvas: HTMLCanvasElement;
  let player: H264Player | null = null;
  const supported = H264Player.supported();
  const hasFrames = $derived((stats?.decoded ?? 0) > 0);

  const codecHint = $derived(
    (
      {
        windows: "This shouldn't happen on Windows: update Microsoft Edge WebView2.",
        linux: 'On Linux, install the GStreamer plugins (gstreamer1.0-libav and gstreamer1.0-plugins-bad).',
        android: 'Update "Android System WebView" from the Play Store.',
        ios: 'Video needs iOS 16.4 or newer.',
        macos: 'Video needs macOS 13 or newer.',
      } as Record<string, string>
    )[platform.os] ?? 'Use a browser with WebCodecs (Chrome, Edge or Safari 16.4+).',
  );
  const blockedHint = $derived(
    platform.os === 'windows'
      ? 'No packets arrived. Check the Windows Firewall (public networks).'
      : `No packets arrived. Check that the ${platform.mobile ? 'phone' : 'computer'} is on the drone's Wi-Fi and that UDP port 6038 is open.`,
  );

  onMount(() => {
    player = new H264Player(canvas, (s) => (stats = s));
    player.onFrame = analyzeFrame;
    let off = () => {};
    void initDrone().then((b) => {
      off = b.onVideo((p) => player?.push(p));
    });
    return () => {
      off();
      player?.close();
      player = null;
    };
  });

  $effect(() => {
    if (!drone.videoOn) {
      player?.reset();
      stats = null;
    }
  });
</script>

<div class="video">
  <canvas bind:this={canvas} class:visible={drone.videoOn && hasFrames} width="960" height="720"></canvas>

  {#if !supported || stats?.unsupported}
    <div class="placeholder">
      <Icon name="triangle-alert" size={34} stroke={1.5} />
      <p>This system can't decode the drone's H.264 video{stats?.codec ? ` (${stats.codec})` : ''}.</p>
      <p class="hint">{codecHint}</p>
    </div>
  {:else if drone.conn !== 'connected'}
    <!-- Sem link: o painel de procura (LinkStatus) fica por cima. -->
  {:else if !drone.videoOn}
    <div class="placeholder">
      <Icon name="video" size={30} stroke={1.5} />
      <p>Video off</p>
      <button class="btn" onclick={startVideo}><Icon name="video" size={16} /> Turn video on</button>
    </div>
  {:else if !hasFrames}
    <div class="placeholder">
      <Icon name="refresh-ccw" size={28} stroke={1.5} class="spin" />
      <p>Waiting for video from the drone…</p>
      {#if drone.noVideo}
        <p class="hint">{blockedHint}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .video {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: #050505;
  }

  canvas {
    width: 100%;
    height: 100%;
    object-fit: contain;
    opacity: 0;
    transition: opacity 0.3s;
  }

  canvas.visible {
    opacity: 1;
  }

  .placeholder {
    position: absolute;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    max-width: 420px;
    padding: 18px 22px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: rgb(17 17 19 / 0.9);
    color: var(--muted);
    text-align: center;
  }

  .placeholder p {
    margin: 0;
    font-weight: 500;
  }

  .hint {
    max-width: 360px;
    color: var(--warn);
    font-size: 13px;
  }
</style>
