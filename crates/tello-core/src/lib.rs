//! Núcleo do cliente Tello.
//!
//! Implementa do zero o protocolo binário usado pelo app oficial do drone
//! (UDP 8889, vídeo na porta anunciada no handshake).
//!
//! Há dois pontos de entrada: [`Drone::start`] começa uma sessão que procura o
//! drone em segundo plano e (re)conecta sozinha; [`Drone::connect`] bloqueia até
//! o handshake terminar. Os dois devolvem um handle para enviar ações e sticks;
//! tudo que chega do drone (telemetria, vídeo, avisos) é entregue pelo
//! [`EventSink`].

pub mod app;
pub mod blackbox;
mod client;
pub mod conditions;
pub mod config;
mod control;
pub mod error;
pub mod model;
pub mod mp4;
pub mod net;
pub mod report;
pub mod util;
pub mod video;
pub mod video_link;

pub use blackbox::{Blackbox, Channel, Dir, Entry};
pub use client::Drone;
pub use config::{Config, Safety, VideoPolicy};
pub use error::Error;
pub use model::*;
pub use video::{NalAssembler, VideoFrame};
