use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// O drone não respondeu dentro do prazo.
    Timeout(String),
    /// O drone respondeu, mas recusou o comando.
    Refused(String),
    /// A sessão foi encerrada.
    NotConnected,
    /// Sem link com o drone agora; a sessão continua tentando conectar.
    NoLink,
    Protocol(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "network error: {e}"),
            Error::Timeout(what) => write!(f, "no answer from the drone: {what}"),
            Error::Refused(msg) => write!(f, "the drone refused the command: {msg}"),
            Error::NotConnected => write!(f, "not connected"),
            Error::NoLink => write!(f, "the drone is not connected right now; try again once it reconnects"),
            Error::Protocol(msg) => write!(f, "protocol error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}
