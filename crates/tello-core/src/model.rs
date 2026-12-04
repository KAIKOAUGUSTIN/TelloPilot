//! Tipos compartilhados entre o protocolo e a UI.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::report::FlightSummary;
use crate::video::VideoFrame;

/// Comandos de voo contínuos, cada eixo em -1.0..=1.0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sticks {
    /// Esquerda (-) / direita (+).
    pub roll: f32,
    /// Trás (-) / frente (+).
    pub pitch: f32,
    /// Descer (-) / subir (+).
    pub throttle: f32,
    /// Girar anti-horário (-) / horário (+).
    pub yaw: f32,
}

impl Sticks {
    pub const NEUTRAL: Sticks = Sticks { roll: 0.0, pitch: 0.0, throttle: 0.0, yaw: 0.0 };

    pub fn clamped(self) -> Self {
        let c = |v: f32| if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        Sticks { roll: c(self.roll), pitch: c(self.pitch), throttle: c(self.throttle), yaw: c(self.yaw) }
    }

    pub fn scaled(self, k: f32) -> Self {
        Sticks { roll: self.roll * k, pitch: self.pitch * k, throttle: self.throttle * k, yaw: self.yaw * k }
    }

    pub fn is_neutral(&self) -> bool {
        *self == Self::NEUTRAL
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlipDir {
    Forward,
    Back,
    Left,
    Right,
    ForwardLeft,
    ForwardRight,
    BackLeft,
    BackRight,
}

impl FlipDir {
    pub fn is_diagonal(self) -> bool {
        matches!(self, FlipDir::ForwardLeft | FlipDir::ForwardRight | FlipDir::BackLeft | FlipDir::BackRight)
    }
}

/// EZ Shots do app oficial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmartVideo {
    Spin360,
    Circle,
    UpAndAway,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Takeoff,
    Land,
    /// Corta os motores imediatamente.
    Emergency,
    /// Para e paira no lugar.
    Stop,
    Flip {
        dir: FlipDir,
    },
    ThrowAndGo,
    PalmLand,
    Bounce {
        on: bool,
    },
    SmartVideo {
        mode: SmartVideo,
    },
    TakePhoto,
    StreamOn,
    StreamOff,
    /// Ativa o "modo rápido" dos sticks.
    SetFastMode {
        on: bool,
    },
    SetMaxHeight {
        m: u16,
    },
    /// 0 = automático; 1..5 = 1, 1,5, 2, 3 e 4 Mbps.
    SetVideoBitrate {
        level: u8,
    },
    /// Calibração da IMU, com o drone no chão.
    CalibrateImu,
    /// Calibração do centro de massa (experimental), com o drone pairando
    /// baixo e os sticks no centro.
    CalibrateCog,
}

/// Telemetria normalizada. Campos que o drone ainda não informou ficam `None`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    pub battery: Option<u8>,
    /// Altura relativa à decolagem, em cm.
    pub height_cm: Option<i32>,
    pub pitch_deg: Option<i32>,
    pub roll_deg: Option<i32>,
    pub yaw_deg: Option<i32>,
    /// Velocidades em dm/s.
    pub speed_x: Option<i32>,
    pub speed_y: Option<i32>,
    pub speed_z: Option<i32>,
    /// Tempo de motor ligado, em segundos.
    pub flight_time_s: Option<u32>,
    pub wifi_strength: Option<u8>,
    pub flying: Option<bool>,
    pub battery_low: Option<bool>,
    /// Luz para a câmera de baixo: 0 = suficiente, 1 = pouca luz.
    pub light_strength: Option<u8>,
    pub fast_mode: Option<bool>,
    /// Vento forte detectado pelo drone.
    pub wind: Option<bool>,
    /// Interferência no Wi-Fi, em %.
    pub wifi_interference: Option<u8>,
}

/// Condição do ambiente ou do link que costuma deixar o voo instável.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Pouca luz para a câmera de baixo: o drone perde a referência e deriva.
    LowLight,
    Wind,
    WeakSignal,
    /// Alto demais para a câmera de baixo enxergar o chão.
    HighAltitude,
}

impl Condition {
    pub fn warning(self) -> WarningCode {
        match self {
            Condition::LowLight => WarningCode::LowLight,
            Condition::Wind => WarningCode::Wind,
            Condition::WeakSignal => WarningCode::WeakSignal,
            Condition::HighAltitude => WarningCode::HighAltitude,
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Condition::LowLight => {
                "Too dark for the downward camera: the drone may drift. Fly somewhere brighter, over a textured floor."
            }
            Condition::Wind => "The drone detected strong wind. Fly low and close, or land.",
            Condition::WeakSignal => "Weak Wi-Fi signal. Move closer to the drone and keep walls out of the way.",
            Condition::HighAltitude => {
                "Above 6 m the downward camera can't see the ground and the drone may drift. Come down a little."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningCode {
    /// O drone aceitou a conexão, mas a telemetria não chega: firewall.
    NoState,
    /// O vídeo foi ligado mas nenhum pacote chegou: firewall.
    NoVideo,
    /// A telemetria parou de chegar durante a conexão.
    LinkLost,
    LinkRestored,
    /// Pouso automático por bateria baixa.
    AutoLand,
    /// Condições de voo (ver [`Condition`]).
    LowLight,
    Wind,
    WeakSignal,
    HighAltitude,
    Other,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DroneEvent {
    /// Handshake concluído (também depois de cada reconexão).
    Connected,
    /// A sessão terminou.
    Disconnected {
        reason: String,
    },
    /// Sem link: procurando o drone (antes da primeira conexão ou depois de o
    /// link cair). `attempt` conta os handshakes tentados; fora do Wi-Fi do
    /// drone nada é tentado.
    Searching {
        attempt: u32,
        on_drone_wifi: bool,
    },
    Telemetry {
        data: Telemetry,
    },
    Warning {
        code: WarningCode,
        message: String,
    },
    /// O conjunto de condições ativas mudou.
    Conditions {
        active: Vec<Condition>,
    },
    /// Resumo do vídeo no último segundo (enquanto o vídeo está ligado).
    VideoStats(VideoStats),
    PhotoSaved {
        path: String,
    },
    /// Andamento da calibração da IMU.
    Calibration(Calibration),
    /// O voo terminou; `path` é o HTML salvo (quando há pasta configurada).
    FlightReport {
        path: Option<String>,
        summary: FlightSummary,
    },
    /// Frame H.264 completo (Annex B). Não é serializado: vai por canal binário.
    #[serde(skip)]
    Video(VideoFrame),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct VideoStats {
    pub fps: u16,
    pub kbps: u32,
    /// Pacotes perdidos, em %.
    pub loss_pct: Option<f32>,
    /// Nível de taxa em uso (1..5), quando foi o app que escolheu.
    pub level: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationState {
    Running,
    /// Terminou: o drone precisa ser desligado e ligado de novo.
    Done,
    /// O drone não chegou a 100% no tempo limite.
    TimedOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Calibration {
    /// Posições já aceitas pelo drone (0..=6).
    pub steps: u8,
    /// Andamento informado pelo drone, em %.
    pub progress: u8,
    pub state: CalibrationState,
}

pub type EventSink = Arc<dyn Fn(DroneEvent) + Send + Sync>;
