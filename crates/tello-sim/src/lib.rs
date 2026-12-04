//! Simulador de Tello: fala o protocolo do app como o drone real (handshake,
//! confirmações, telemetria binária, sticks, fotos) e transmite um vídeo H.264
//! de teste. Serve para desenvolver a UI e para os testes de integração, sem
//! precisar do drone.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tello_core::NalAssembler;

mod app;

/// Vídeo de teste 960x720 a 30 fps (H.264 Main, gerado uma vez com ffmpeg).
pub const FIXTURE_H264: &[u8] = include_bytes!("../fixtures/sample.h264");
/// Foto de teste enviada no lugar da foto de 5 MP.
pub const FIXTURE_JPEG: &[u8] = include_bytes!("../fixtures/photo.jpg");
const VIDEO_CHUNK: usize = 1460;

#[derive(Clone, Debug)]
pub struct SimConfig {
    /// Endereço de comandos (porta 0 = qualquer livre).
    pub bind: SocketAddr,
    pub battery: u8,
    /// Multiplica a duração das manobras (testes usam valores pequenos).
    pub time_scale: f32,
    /// Pouso automático sem comandos, como o drone real (15 s).
    pub auto_land_after: Duration,
}

impl Default for SimConfig {
    fn default() -> Self {
        SimConfig {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8889),
            battery: 87,
            time_scale: 1.0,
            auto_land_after: Duration::from_secs(15),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct State {
    /// Quem fez o handshake (conn_req).
    client: Option<SocketAddr>,
    flying: bool,
    height_cm: f32,
    yaw_deg: f32,
    battery: f32,
    streaming: bool,
    last_cmd: Instant,
    rc: [i32; 4],
    motor_time_s: f32,
    auto_landed: bool,
    /// Porta de vídeo anunciada no handshake.
    video_port: u16,
    fast: bool,
    /// Ambiente: pouca luz para a câmera de baixo, vento forte.
    light_poor: bool,
    wind: bool,
    /// Sinal e interferência do Wi-Fi, em %.
    wifi: (u8, u8),
    /// Pacotes de vídeo descartados, em %.
    video_loss: u8,
    /// Último nível de taxa pedido (VIDEO_RATE).
    video_rate: Option<u8>,
    /// Início da calibração da IMU.
    calibration: Option<Instant>,
}

pub(crate) struct Inner {
    cfg: SimConfig,
    sock: UdpSocket,
    running: AtomicBool,
    /// Fora do ar: ignora o que chega e não envia nada (Wi-Fi caiu).
    offline: AtomicBool,
    state: Mutex<State>,
    received: Mutex<Vec<String>>,
    verbose: bool,
}

pub struct Sim {
    inner: Arc<Inner>,
    threads: Vec<JoinHandle<()>>,
}

impl Sim {
    pub fn start(cfg: SimConfig) -> io::Result<Sim> {
        Self::start_inner(cfg, false)
    }

    /// Como [`Sim::start`], imprimindo cada comando recebido.
    pub fn start_verbose(cfg: SimConfig) -> io::Result<Sim> {
        Self::start_inner(cfg, true)
    }

    fn start_inner(cfg: SimConfig, verbose: bool) -> io::Result<Sim> {
        let sock = UdpSocket::bind(cfg.bind)?;
        sock.set_read_timeout(Some(Duration::from_millis(100)))?;
        let state = State {
            client: None,
            flying: false,
            height_cm: 0.0,
            yaw_deg: 0.0,
            battery: cfg.battery as f32,
            streaming: false,
            last_cmd: Instant::now(),
            rc: [0; 4],
            motor_time_s: 0.0,
            auto_landed: false,
            video_port: 0,
            fast: false,
            light_poor: false,
            wind: false,
            wifi: (90, 0),
            video_loss: 0,
            video_rate: None,
            calibration: None,
        };
        let inner = Arc::new(Inner {
            cfg,
            sock,
            running: AtomicBool::new(true),
            offline: AtomicBool::new(false),
            state: Mutex::new(state),
            received: Mutex::new(Vec::new()),
            verbose,
        });
        let mut threads = Vec::new();
        for (name, f) in [
            ("sim-cmd", Inner::command_loop as fn(&Arc<Inner>)),
            ("sim-state", Inner::state_loop),
            ("sim-video", Inner::video_loop),
        ] {
            let inner = inner.clone();
            threads.push(thread::Builder::new().name(name.into()).spawn(move || f(&inner))?);
        }
        Ok(Sim { inner, threads })
    }

    pub fn addr(&self) -> SocketAddr {
        self.inner.sock.local_addr().expect("simulator socket")
    }

    /// Todos os comandos recebidos, exceto os sticks.
    pub fn received(&self) -> Vec<String> {
        self.inner.received.lock().unwrap().clone()
    }

    /// Últimos sticks recebidos, em -100..=100 (roll, pitch, throttle, yaw).
    pub fn last_rc(&self) -> [i32; 4] {
        self.inner.state.lock().unwrap().rc
    }

    pub fn flying(&self) -> bool {
        self.inner.state.lock().unwrap().flying
    }

    pub fn height_cm(&self) -> f32 {
        self.inner.state.lock().unwrap().height_cm
    }

    pub fn auto_landed(&self) -> bool {
        self.inner.state.lock().unwrap().auto_landed
    }

    pub fn streaming(&self) -> bool {
        self.inner.state.lock().unwrap().streaming
    }

    /// Um cliente fez o handshake.
    pub fn connected(&self) -> bool {
        self.inner.state.lock().unwrap().client.is_some()
    }

    pub fn fast_mode(&self) -> bool {
        self.inner.state.lock().unwrap().fast
    }

    pub fn set_battery(&self, pct: u8) {
        self.inner.state.lock().unwrap().battery = pct as f32;
    }

    /// Pouca luz para a câmera de baixo.
    pub fn set_light_poor(&self, poor: bool) {
        self.inner.state.lock().unwrap().light_poor = poor;
    }

    /// Vento forte.
    pub fn set_wind(&self, wind: bool) {
        self.inner.state.lock().unwrap().wind = wind;
    }

    /// Descarta esta porcentagem dos pacotes de vídeo.
    pub fn set_video_loss(&self, pct: u8) {
        self.inner.state.lock().unwrap().video_loss = pct.min(100);
    }

    /// Último nível de taxa do vídeo pedido pelo cliente.
    pub fn video_rate(&self) -> Option<u8> {
        self.inner.state.lock().unwrap().video_rate
    }

    /// Sinal e interferência do Wi-Fi, em %.
    pub fn set_wifi(&self, strength: u8, interference: u8) {
        self.inner.state.lock().unwrap().wifi = (strength, interference);
    }

    /// Simula a queda do Wi-Fi: nada entra nem sai até voltar.
    pub fn set_offline(&self, offline: bool) {
        self.inner.offline.store(offline, Ordering::SeqCst);
    }

    pub fn stop(&mut self) {
        self.inner.running.store(false, Ordering::SeqCst);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

impl Drop for Sim {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Inner {
    fn running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    fn offline(&self) -> bool {
        self.offline.load(Ordering::Relaxed)
    }

    fn scaled(&self, secs: f32) -> Duration {
        Duration::from_secs_f32((secs * self.cfg.time_scale).max(0.0))
    }

    fn command_loop(self: &Arc<Self>) {
        let mut buf = [0u8; 2048];
        while self.running() {
            let Ok((n, from)) = self.sock.recv_from(&mut buf) else { continue };
            if self.offline() {
                continue;
            }
            self.handle_app(&buf[..n], from);
        }
    }

    fn state_loop(self: &Arc<Self>) {
        let mut last = Instant::now();
        let mut tick = 0u32;
        while self.running() {
            thread::sleep(Duration::from_millis(100));
            tick = tick.wrapping_add(1);
            let dt = last.elapsed().as_secs_f32();
            last = Instant::now();
            let snapshot = {
                let mut s = self.state.lock().unwrap();
                if s.flying {
                    let climb = s.rc[2] as f32 / 100.0 * 100.0; // até 1 m/s
                    s.height_cm = (s.height_cm + climb * dt).clamp(10.0, 1000.0);
                    s.yaw_deg += s.rc[3] as f32 / 100.0 * 90.0 * dt;
                    s.motor_time_s += dt;
                    s.battery = (s.battery - dt / 20.0).max(0.0);
                    if s.last_cmd.elapsed() > self.cfg.auto_land_after {
                        s.flying = false;
                        s.height_cm = 0.0;
                        s.auto_landed = true;
                    }
                }
                if self.offline() {
                    continue;
                }
                s.clone()
            };
            self.app_telemetry(&snapshot, tick);
        }
    }

    fn video_loop(self: &Arc<Self>) {
        let out = match UdpSocket::bind((self.cfg.bind.ip(), 0)) {
            Ok(s) => s,
            Err(_) => return,
        };
        let frames = fixture_frames();
        let mut i = 0;
        // Gerador simples (LCG) para escolher os pacotes perdidos sem depender de `rand`.
        let mut seed = 0x2545_f491_u32;
        let mut drop_packet = |loss: u8| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            loss > 0 && ((seed >> 16) % 100) < loss as u32
        };
        let frame_time = Duration::from_micros(33_333);
        let mut next = Instant::now();
        while self.running() {
            let (streaming, client, port, loss) = {
                let s = self.state.lock().unwrap();
                (s.streaming, s.client, s.video_port, s.video_loss)
            };
            match (streaming, client) {
                (true, Some(c)) if !frames.is_empty() && !self.offline() => {
                    let frame = &frames[i % frames.len()];
                    // Cabeçalho de 2 bytes: nº do frame, fragmento | 0x80 no último.
                    let chunks: Vec<_> = frame.chunks(VIDEO_CHUNK - 2).collect();
                    for (k, chunk) in chunks.iter().enumerate() {
                        let last = if k + 1 == chunks.len() { 0x80 } else { 0 };
                        let mut pkt = vec![i as u8, k as u8 | last];
                        pkt.extend_from_slice(chunk);
                        if !drop_packet(loss) {
                            let _ = out.send_to(&pkt, (c.ip(), port));
                        }
                    }
                    i += 1;
                    next += frame_time;
                    let now = Instant::now();
                    if next > now {
                        thread::sleep(next - now);
                    } else {
                        next = now;
                    }
                }
                _ => {
                    i = 0;
                    thread::sleep(Duration::from_millis(50));
                    next = Instant::now();
                }
            }
        }
    }
}

/// Divide o vídeo de teste em frames (access units) Annex B.
pub fn fixture_frames() -> Vec<Vec<u8>> {
    let mut asm = NalAssembler::new();
    let mut frames: Vec<Vec<u8>> = asm.push(FIXTURE_H264).into_iter().map(|f| f.data).collect();
    frames.extend(asm.flush().into_iter().map(|f| f.data));
    frames
}
