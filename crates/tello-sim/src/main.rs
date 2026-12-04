use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tello_sim::{Sim, SimConfig};

const HELP: &str = "\
tello-sim — Tello simulator for development

USAGE: tello-sim [options]

  --battery <0-100>     starting battery (default 87)
  --port <n>            command port (default 8889)
  --public              accept connections from the network (default: 127.0.0.1 only)

In Tello Pilot, open Settings → Connection and use the drone address 127.0.0.1.";

fn main() {
    let mut cfg = SimConfig::default();
    let mut ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let mut port = 8889;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| fail(&format!("missing value for {arg}")));
        match arg.as_str() {
            "--battery" => cfg.battery = parse(&value()),
            "--port" => port = parse(&value()),
            "--public" => ip = IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            "-h" | "--help" => {
                println!("{HELP}");
                return;
            }
            other => fail(&format!("unknown option: {other}")),
        }
    }
    cfg.bind = SocketAddr::new(ip, port);
    let sim = Sim::start_verbose(cfg).unwrap_or_else(|e| fail(&format!("could not open the port: {e}")));
    println!("Simulator listening on {}. Ctrl+C to quit.", sim.addr());
    loop {
        std::thread::park();
    }
}

fn parse<T: std::str::FromStr>(s: &str) -> T {
    s.parse().unwrap_or_else(|_| fail(&format!("invalid value: {s}")))
}

fn fail(msg: &str) -> ! {
    eprintln!("error: {msg}\n\n{HELP}");
    std::process::exit(2)
}
