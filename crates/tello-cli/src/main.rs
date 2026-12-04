//! `tello-cli`: diagnóstico da conexão com o drone, sem decolar.

use std::fs::File;
use std::io::{self, BufRead, BufWriter, IsTerminal, Write};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tello_core::mp4::Mp4Writer;
use tello_core::net::check_network;
use tello_core::video::{find_sps, nal_types, parse_sps};
use tello_core::{Action, Config, Drone, DroneEvent, Telemetry};

const HELP: &str = "\
tello-cli — Tello connection check (never takes off)

USAGE:
  tello-cli [options]

OPTIONS:
  --ip <ip>          drone address (default 192.168.10.1; simulator: 127.0.0.1)
  --seconds <n>      length of the telemetry and video steps (default 10)
  --out <folder>     where to save the video and the log (default: current folder)
  --no-pause         don't wait for Enter at the end";

struct Options {
    ip: Option<IpAddr>,
    seconds: u64,
    out_dir: PathBuf,
    pause: bool,
}

fn main() {
    let opts = parse_args();
    let ok = diag(&opts);
    if opts.pause && io::stdin().is_terminal() {
        print!("\nPress Enter to exit...");
        let _ = io::stdout().flush();
        let _ = io::stdin().lock().read_line(&mut String::new());
    }
    std::process::exit(if ok { 0 } else { 1 });
}

fn parse_args() -> Options {
    let mut opts = Options { ip: None, seconds: 10, out_dir: PathBuf::from("."), pause: true };
    let mut args = std::env::args().skip(1).peekable();
    match args.peek().map(String::as_str) {
        // `diag` era o comando padrão; continua aceito.
        Some("diag") => {
            args.next();
        }
        Some("shell") => fail("the shell mode was removed: it sent text commands of the official SDK"),
        _ => {}
    }
    while let Some(arg) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| fail(&format!("missing value for {arg}")));
        // Os nomes antigos em português continuam aceitos.
        match arg.as_str() {
            "--ip" => opts.ip = Some(value().parse().unwrap_or_else(|_| fail("invalid IP address"))),
            "--seconds" | "--segundos" => opts.seconds = value().parse().unwrap_or_else(|_| fail("invalid number")),
            "--out" | "--saida" => opts.out_dir = PathBuf::from(value()),
            "--no-pause" | "--sem-pausa" => opts.pause = false,
            "-h" | "--help" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            other => fail(&format!("unknown option: {other}")),
        }
    }
    opts
}

fn fail(msg: &str) -> ! {
    eprintln!("error: {msg}\n\n{HELP}");
    std::process::exit(2)
}

#[derive(Default)]
struct Collected {
    telemetry: Option<Telemetry>,
    warnings: Vec<String>,
    video: Option<(Mp4Writer, Instant)>,
    sps: Option<String>,
    nal_summary: Vec<String>,
}

fn diag(opts: &Options) -> bool {
    let mut cfg = Config::default();
    if let Some(ip) = opts.ip {
        cfg.drone_ip = ip;
    }
    // Um diagnóstico não deve ficar reconectando: uma queda aparece como falha.
    cfg.auto_reconnect = false;
    let stamp = tello_core::util::utc_stamp();
    let secs = opts.seconds.max(1);
    println!("== Tello connection check (no takeoff) ==\n");

    // 1. Rede
    let net = check_network(cfg.drone_ip);
    let wifi_ok = net.same_subnet;
    match net.local_ip {
        Some(ip) if wifi_ok => println!("[ok]    Network: local IP {ip}, same network as the drone {}", cfg.drone_ip),
        Some(ip) => println!(
            "[warn]  Network: local IP {ip} is not on the drone's network ({}). Join the TELLO-XXXXXX Wi-Fi.",
            cfg.drone_ip
        ),
        None => println!("[warn]  Network: no route to {}. Is Wi-Fi on?", cfg.drone_ip),
    }

    // 2. Conexão
    let telemetry_packets = Arc::new(AtomicUsize::new(0));
    let frames = Arc::new(AtomicUsize::new(0));
    let keyframes = Arc::new(AtomicUsize::new(0));
    let collected = Arc::new(Mutex::new(Collected::default()));
    let sink = {
        let (telemetry_packets, frames, keyframes, collected) =
            (telemetry_packets.clone(), frames.clone(), keyframes.clone(), collected.clone());
        Arc::new(move |e: DroneEvent| match e {
            DroneEvent::Telemetry { data } => {
                telemetry_packets.fetch_add(1, Ordering::Relaxed);
                collected.lock().unwrap().telemetry = Some(data);
            }
            DroneEvent::Warning { message, .. } => collected.lock().unwrap().warnings.push(message),
            DroneEvent::Video(f) => {
                frames.fetch_add(1, Ordering::Relaxed);
                keyframes.fetch_add(f.keyframe as usize, Ordering::Relaxed);
                let mut c = collected.lock().unwrap();
                if c.sps.is_none() {
                    if let Some(info) = find_sps(&f.data).and_then(parse_sps) {
                        c.sps = Some(format!(
                            "H.264 {} level {:.1}, {}x{} ({})",
                            info.profile_name(),
                            info.level_idc as f32 / 10.0,
                            info.width,
                            info.height,
                            info.codec_string()
                        ));
                    }
                }
                if c.nal_summary.len() < 6 {
                    let types: Vec<String> = nal_types(&f.data).iter().map(|t| t.to_string()).collect();
                    c.nal_summary.push(format!("[{}]{}", types.join(" "), if f.keyframe { "*" } else { "" }));
                }
                if let Some((w, start)) = c.video.as_mut() {
                    let at = start.elapsed();
                    let _ = w.write_frame(&f.data, f.keyframe, at);
                }
            }
            _ => {}
        })
    };

    print!("[...]   Connecting to the drone at {} ... ", cfg.drone_ip);
    let _ = io::stdout().flush();
    let drone = match Drone::connect(cfg, sink) {
        Ok(d) => {
            println!("ok");
            d
        }
        Err(e) => {
            println!("failed\n[error] {e}");
            return false;
        }
    };
    let start = Instant::now();
    while drone.firmware().is_none() && start.elapsed() < Duration::from_secs(2) {
        sleep(Duration::from_millis(50));
    }
    println!("[ok]    Handshake: firmware {}", drone.firmware().as_deref().unwrap_or("?"));

    // 3. Telemetria
    println!("\n-- Telemetry for {secs} s --");
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(secs) {
        sleep(Duration::from_secs(1));
        match collected.lock().unwrap().telemetry.clone() {
            Some(t) => println!(
                "  battery {}%  height {} cm  Wi-Fi {}%  light {}  pitch/roll/yaw {}/{}/{}",
                show(t.battery),
                show(t.height_cm),
                show(t.wifi_strength),
                match t.light_strength {
                    Some(0) => "ok",
                    Some(_) => "low",
                    None => "?",
                },
                show(t.pitch_deg),
                show(t.roll_deg),
                show(t.yaw_deg)
            ),
            None => println!("  (no telemetry yet)"),
        }
    }
    // A telemetria de voo chega a ~10 Hz.
    let telemetry_ok = telemetry_packets.load(Ordering::Relaxed) > secs as usize * 3;

    // 4. Vídeo
    let video_path = opts.out_dir.join(format!("tello-video-{stamp}.mp4"));
    println!("\n-- Video for {secs} s --");
    match Mp4Writer::create(&video_path) {
        Ok(w) => collected.lock().unwrap().video = Some((w, Instant::now())),
        Err(e) => println!("  could not create {}: {e}", video_path.display()),
    }
    if let Err(e) = drone.action(&Action::StreamOn) {
        println!("  starting the video failed: {e}");
    }
    sleep(Duration::from_secs(secs));
    let _ = drone.action(&Action::StreamOff);
    let mut c = collected.lock().unwrap();
    let recording = c.video.take().map(|(w, _)| w.finish());
    let nal_summary = c.nal_summary.join(" ");
    let sps = c.sps.clone();
    let warnings = c.warnings.clone();
    drop(c);
    let frames = frames.load(Ordering::Relaxed);
    let keyframes = keyframes.load(Ordering::Relaxed);
    let video_ok = frames > 0;
    println!("  {frames} frames received ({keyframes} key). {}", sps.as_deref().unwrap_or(""));
    if !nal_summary.is_empty() {
        println!("  NAL types in the first frames (* = key): {nal_summary}");
    }

    // 5. Log
    let log_path = opts.out_dir.join(format!("tello-log-{stamp}.jsonl"));
    let log_saved = File::create(&log_path).and_then(|f| drone.blackbox().export_jsonl(BufWriter::new(f)));
    drone.disconnect();

    // Resumo
    println!("\n== Summary ==");
    line(wifi_ok, "Tello Wi-Fi", "this computer doesn't seem to be on the TELLO-XXXXXX Wi-Fi");
    line(true, "Handshake (UDP 8889)", "");
    line(
        telemetry_ok,
        "Telemetry (UDP 8889)",
        "blocked: allow the program in the Windows Firewall for public networks",
    );
    line(
        video_ok,
        "Video (UDP 6038)",
        "nothing arrived: allow the program in the Windows Firewall for public networks",
    );
    for w in &warnings {
        println!("        warning: {w}");
    }
    match recording {
        Some(Ok(info)) => println!(
            "\nVideo saved to {} ({} frames, {:.1} s).",
            info.path.display(),
            info.frames,
            info.duration.as_secs_f32()
        ),
        _ => println!("\nNo video recorded."),
    }
    match log_saved {
        Ok(()) => println!("Log saved to {}. Send this file if something went wrong.", log_path.display()),
        Err(e) => println!("Could not save the log: {e}"),
    }
    wifi_ok && telemetry_ok && video_ok
}

fn line(ok: bool, what: &str, hint: &str) {
    if ok {
        println!("[ok]    {what}");
    } else {
        println!("[fail]  {what}: {hint}");
    }
}

fn show<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map(|v| v.to_string()).unwrap_or_else(|| "?".into())
}
