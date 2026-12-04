use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::blackbox::{Blackbox, Channel};
use crate::control::Shared;
use crate::net::check_network;
use crate::report::ReportOptions;
use crate::{app, Action, Config, DroneEvent, Error, EventSink, Safety, Sticks, Telemetry, VideoPolicy};

/// Sem telemetria por este tempo, o driver é refeito do zero (sockets novos:
/// no celular, os antigos ficam presos à rede Wi-Fi que caiu).
const RELINK_AFTER: Duration = Duration::from_secs(5);
/// Intervalo entre as tentativas de conexão no Wi-Fi do drone.
const RETRY_EVERY: Duration = Duration::from_secs(2);
/// Fora do Wi-Fi do drone, a rede é conferida neste intervalo.
const NETWORK_POLL: Duration = Duration::from_secs(1);
const WATCH_TICK: Duration = Duration::from_millis(200);

/// Interface do driver do protocolo.
pub(crate) trait Driver: Send + Sync {
    fn firmware(&self) -> Option<String>;
    fn action(&self, action: &Action) -> Result<String, Error>;
    /// Encerra as threads e os sockets deste driver (a sessão continua).
    fn shutdown(&self);
}

/// Sessão com um drone: conectada, ou procurando por ele.
pub struct Drone {
    session: Arc<Session>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

/// Estado que sobrevive às reconexões; o driver é trocado a cada uma.
struct Session {
    shared: Arc<Shared>,
    config: Config,
    /// `None` enquanto não há link (procurando ou refazendo a conexão).
    driver: RwLock<Option<Arc<dyn Driver>>>,
    /// Última versão conhecida, para quando não há driver.
    firmware: Mutex<Option<String>>,
}

fn open(config: &Config, shared: &Arc<Shared>) -> Result<Arc<dyn Driver>, Error> {
    Ok(Arc::new(app::driver::connect(config, shared.clone())?))
}

impl Drone {
    /// Começa a sessão sem bloquear. Em segundo plano, espera o aparelho entrar
    /// no Wi-Fi do drone, conecta e, se o link cair, conecta de novo. O
    /// andamento chega como [`DroneEvent::Searching`] e [`DroneEvent::Connected`].
    pub fn start(config: Config, sink: EventSink) -> Drone {
        Self::start_with_blackbox(config, sink, Arc::new(Blackbox::new(100_000)))
    }

    /// Como [`Drone::start`], usando uma caixa-preta existente (que sobrevive entre sessões).
    pub fn start_with_blackbox(config: Config, sink: EventSink, blackbox: Arc<Blackbox>) -> Drone {
        let session = Session::new(config, sink, blackbox);
        session.shared.blackbox.info(Channel::Core, format!("looking for the drone at {}", session.config.drone_ip));
        let worker = session.spawn(|s| {
            if s.search(true) && s.config.auto_reconnect {
                s.watch();
            }
        });
        Drone { session, worker: Mutex::new(Some(worker)) }
    }

    /// Conecta e bloqueia até o handshake terminar (alguns segundos no máximo).
    /// Com `auto_reconnect`, a conexão é refeita sozinha se o link cair.
    pub fn connect(config: Config, sink: EventSink) -> Result<Drone, Error> {
        Self::connect_with_blackbox(config, sink, Arc::new(Blackbox::new(100_000)))
    }

    /// Como [`Drone::connect`], usando uma caixa-preta existente.
    pub fn connect_with_blackbox(config: Config, sink: EventSink, blackbox: Arc<Blackbox>) -> Result<Drone, Error> {
        let session = Session::new(config, sink, blackbox);
        session.shared.blackbox.info(Channel::Core, format!("connecting to {}", session.config.drone_ip));
        let driver = open(&session.config, &session.shared)?;
        session.install(driver, true);
        let worker = session.config.auto_reconnect.then(|| session.spawn(|s| s.watch()));
        Ok(Drone { session, worker: Mutex::new(worker) })
    }

    fn shared(&self) -> &Shared {
        &self.session.shared
    }

    /// Versão do firmware, quando o drone já informou.
    pub fn firmware(&self) -> Option<String> {
        let mut last = self.session.firmware.lock().unwrap();
        if let Some(fw) = self.session.driver().and_then(|d| d.firmware()) {
            *last = Some(fw);
        }
        last.clone()
    }

    /// Há link com o drone agora.
    pub fn is_connected(&self) -> bool {
        self.shared().running() && self.session.driver().is_some()
    }

    /// Executa uma ação. Bloqueia até o drone responder (manobras podem levar segundos).
    pub fn action(&self, action: &Action) -> Result<String, Error> {
        if !self.shared().running() {
            return Err(Error::NotConnected);
        }
        let driver = self.session.driver().ok_or(Error::NoLink)?;
        let result = driver.action(action);
        if result.is_ok() {
            match action {
                Action::StreamOn => self.shared().set_video_wanted(true),
                Action::StreamOff => self.shared().set_video_wanted(false),
                _ => {}
            }
        }
        result
    }

    /// Atualiza os sticks. Deve ser chamado continuamente (ex.: 30 Hz) enquanto há
    /// entrada; sem atualização por `Safety::stick_timeout_ms` eles voltam ao centro.
    pub fn set_sticks(&self, sticks: Sticks) {
        self.shared().set_sticks(sticks);
    }

    pub fn safety(&self) -> Safety {
        self.shared().safety()
    }

    pub fn set_safety(&self, safety: Safety) {
        self.shared().blackbox.info(Channel::Core, format!("safety: {safety:?}"));
        self.shared().set_safety(safety);
    }

    pub fn telemetry(&self) -> Telemetry {
        self.shared().telemetry()
    }

    pub fn video_policy(&self) -> VideoPolicy {
        self.shared().video_policy()
    }

    /// Troca a política de taxa do vídeo; o driver aplica em até 1 s.
    pub fn set_video_policy(&self, policy: VideoPolicy) {
        self.shared().blackbox.info(Channel::Core, format!("video: {policy:?}"));
        self.shared().set_video_policy(policy);
    }

    pub fn is_flying(&self) -> bool {
        self.shared().is_flying()
    }

    pub fn blackbox(&self) -> &Arc<Blackbox> {
        &self.shared().blackbox
    }

    /// Encerra a sessão (e a procura pelo drone, se ainda não conectou).
    pub fn disconnect(&self) {
        if !self.shared().running.swap(false, Ordering::SeqCst) {
            return;
        }
        // Uma procura ou reconexão em andamento desiste no próximo passo do handshake.
        if let Some(t) = self.worker.lock().unwrap().take() {
            if t.thread().id() != thread::current().id() {
                let _ = t.join();
            }
        }
        if let Some(driver) = self.session.driver.write().unwrap().take() {
            driver.shutdown();
        }
        self.shared().finish_flight(true);
        self.shared().blackbox.info(Channel::Core, "disconnected");
        self.shared().emit(DroneEvent::Disconnected { reason: "session closed".into() });
    }
}

impl Drop for Drone {
    fn drop(&mut self) {
        self.disconnect();
    }
}

impl Session {
    fn new(config: Config, sink: EventSink, blackbox: Arc<Blackbox>) -> Arc<Session> {
        let shared = Arc::new(Shared::new(sink, blackbox, config.safety.clone()));
        shared.set_video_policy(config.video);
        shared.set_report_options(ReportOptions {
            dir: config.report_dir.clone(),
            utc_offset_min: config.utc_offset_min,
        });
        Arc::new(Session { shared, config, driver: RwLock::new(None), firmware: Mutex::new(None) })
    }

    fn spawn(self: &Arc<Self>, f: fn(&Session)) -> JoinHandle<()> {
        let session = self.clone();
        thread::Builder::new().name("tello-link".into()).spawn(move || f(&session)).expect("failed to spawn thread")
    }

    fn driver(&self) -> Option<Arc<dyn Driver>> {
        self.driver.read().unwrap().clone()
    }

    /// Dorme até `d` passar ou a sessão parar.
    fn pause(&self, d: Duration) {
        let until = Instant::now() + d;
        while self.shared.running() && Instant::now() < until {
            thread::sleep(WATCH_TICK);
        }
    }

    /// Refaz a conexão quando a telemetria some.
    fn watch(&self) {
        while self.shared.running() {
            thread::sleep(WATCH_TICK);
            if self.shared.link_lost_for().is_some_and(|d| d >= RELINK_AFTER) {
                self.relink();
            }
        }
    }

    fn relink(&self) {
        if let Some(old) = self.driver.write().unwrap().take() {
            self.shared.blackbox.info(Channel::Core, "link lost: reconnecting");
            old.shutdown();
        }
        self.search(false);
    }

    /// Tenta conectar até conseguir; devolve `false` se a sessão parou antes.
    /// Só tenta o handshake com o aparelho no Wi-Fi do drone.
    fn search(&self, first: bool) -> bool {
        let mut attempt = 0;
        let mut last: Option<(u32, bool)> = None;
        while self.shared.running() {
            let net = check_network(self.config.drone_ip);
            let on_wifi = net.same_subnet;
            if on_wifi {
                attempt += 1;
            }
            if last != Some((attempt, on_wifi)) {
                if !on_wifi && !matches!(last, Some((_, false))) {
                    let ip = net.local_ip.map_or("none".into(), |ip| ip.to_string());
                    self.shared.blackbox.info(Channel::Core, format!("not on the drone's Wi-Fi (local IP: {ip})"));
                }
                last = Some((attempt, on_wifi));
                self.shared.emit(DroneEvent::Searching { attempt, on_drone_wifi: on_wifi });
            }
            if !on_wifi {
                self.pause(NETWORK_POLL);
                continue;
            }
            match open(&self.config, &self.shared) {
                Ok(driver) => {
                    self.install(driver, first);
                    return self.shared.running();
                }
                Err(e) => self.shared.blackbox.info(Channel::Core, format!("connection attempt {attempt}: {e}")),
            }
            self.pause(RETRY_EVERY);
        }
        false
    }

    /// Põe o driver novo no lugar. Depois de uma queda, devolve o que estava
    /// ligado antes dela.
    fn install(&self, driver: Arc<dyn Driver>, first: bool) {
        if !first {
            self.shared.link_reconnected();
        }
        let restore = |action: Action| {
            if let Err(e) = driver.action(&action) {
                self.shared.blackbox.info(Channel::Core, format!("on reconnect, {action:?} failed: {e}"));
            }
        };
        if self.shared.video_wanted() {
            restore(Action::StreamOn);
        }
        if self.shared.telemetry().fast_mode == Some(true) {
            restore(Action::SetFastMode { on: true });
        }
        {
            let mut slot = self.driver.write().unwrap();
            if !self.shared.running() {
                drop(slot);
                driver.shutdown();
                return;
            }
            *slot = Some(driver);
        }
        self.shared.blackbox.info(Channel::Core, if first { "connected" } else { "reconnected" });
        self.shared.emit(DroneEvent::Connected);
    }
}
