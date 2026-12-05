//! Guided session capture: wraps the manual mitmproxy steps in `docs/auth.md` into one command, so a
//! member without a technical background can run `hinge auth capture` instead of mitmproxy by hand.
use crate::session_store::{Session, parse_session, real_env, save_session, session_path};
use crate::ui::{self, Fmt, Kind};
use anyhow::{Context, Result, bail};
use std::io::{IsTerminal, Write};
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const SCRIPT: &str = include_str!("../tools/hinge_token.py");
const PROXY_PORT: u16 = 8080;
const TIMEOUT: Duration = Duration::from_secs(300);

fn local_ip() -> Option<IpAddr> {
    // shortcut: UDP "connect" picks the outbound interface without sending a packet; good enough to
    // print a LAN address for the phone to type in, falls back to "your computer's IP" if it fails.
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    sock.local_addr().ok().map(|a| a.ip())
}

/// Kills mitmdump and removes the temp files (script, session output) on every return path.
/// Ctrl+C is caught in `capture` (via `ctrlc`) so this guard runs on cancel too.
struct Proxy(Child, PathBuf, PathBuf);
impl Drop for Proxy {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
        std::fs::remove_file(&self.1).ok();
        std::fs::remove_file(&self.2).ok();
    }
}

fn instructions(ip: &str) -> String {
    format!(
        "Capturing your Hinge session. Your phone and this computer must be on the SAME Wi-Fi network.\n\
         Turn any VPN OFF only while capturing; you can switch it back on once the success line appears.\n\
         \n\
         1. Set the Wi-Fi proxy on the phone to {ip} : {PROXY_PORT}\n\
         2. Open http://mitm.it in the phone's browser, install the certificate, then enable full trust for it\n\
            (iPhone: Settings > General > About > Certificate Trust Settings)\n\
         3. Force-quit the Hinge app and reopen it\n\
         \n\
         What is mitm.it? A page that only exists while the phone's traffic goes through the proxy this\n\
         command starts. It serves the certificate of the local mitmproxy. The phone must trust it so the\n\
         proxy can read the Hinge app's requests; we only keep the authorization headers, nothing else is\n\
         stored. Trusting it also lets the proxy read ALL the phone's HTTPS traffic until you remove the\n\
         certificate, so remove it when this is done.\n\
         \n\
         Waiting up to 5 minutes for your session (Ctrl+C to stop)..."
    )
}

pub fn capture(print: &dyn Fn(&str), animate: bool) -> Result<(Session, PathBuf)> {
    if Command::new("mitmdump")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_err()
    {
        bail!(
            "mitmproxy is not installed. Install it from https://mitmproxy.org, then run `hinge auth capture` again."
        );
    }

    let script = std::env::temp_dir().join(format!("hinge_token_{}.py", std::process::id()));
    std::fs::write(&script, SCRIPT)?;
    let out = std::env::temp_dir().join(format!("hinge_session_{}.json", std::process::id()));
    std::fs::remove_file(&out).ok();

    let child = Command::new("mitmdump")
        .args([
            "-s",
            script.to_str().unwrap(),
            "-p",
            &PROXY_PORT.to_string(),
            "-q",
        ])
        .env("HINGE_OUT", &out)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("could not start mitmdump")?;
    let _proxy = Proxy(child, script.clone(), out.clone()); // cleanup on every return path

    let ip = local_ip().map_or_else(
        || "<your computer's IP address>".to_string(),
        |ip| ip.to_string(),
    );
    print(&instructions(&ip));

    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = cancelled.clone();
    ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))
        .context("could not install the Ctrl+C handler")?;

    let start = Instant::now();
    let mut frame = 0;
    while !out.exists() {
        if cancelled.load(Ordering::SeqCst) {
            if animate {
                eprint!("{}", ui::ERASE);
            }
            bail!("Cancelled. Nothing was saved.");
        }
        let elapsed = start.elapsed();
        if elapsed > TIMEOUT {
            if animate {
                eprint!("{}", ui::ERASE);
            }
            bail!(
                "No session was captured within 5 minutes. Check the phone's proxy and certificate trust, then try again."
            );
        }
        if animate {
            eprint!(
                "\r{}",
                ui::progress(frame, elapsed.as_secs(), TIMEOUT.as_secs(), 16)
            );
            std::io::stderr().flush().ok();
            frame += 1;
        }
        std::thread::sleep(Duration::from_millis(100)); // fast poll: the wait ends right after capture
    }
    if animate {
        eprint!("{}", ui::ERASE);
    }
    std::thread::sleep(Duration::from_millis(300)); // the file is written, then closed; avoid a half-written read
    let text = std::fs::read_to_string(&out)?;

    Ok((
        parse_session(&text)?,
        session_path(&real_env, std::env::consts::OS),
    ))
}

/// Captures and saves the session. With `json`, the instructions go to stderr so stdout stays
/// machine-readable, and no progress bar is drawn.
pub fn run(json: bool) -> Result<PathBuf> {
    let print = |s: &str| {
        if json {
            eprintln!("{s}");
        } else {
            println!("{s}");
            std::io::stdout().flush().ok();
        }
    };
    let animate = !json && std::io::stderr().is_terminal();
    let (session, path) = capture(&print, animate)?;
    save_session(&session, &path)?;
    Ok(path)
}

/// Reminder printed after a successful capture (text mode only).
pub fn done_notes(f: Fmt) -> String {
    ui::line(
        Kind::Warn,
        "Now turn the phone's Wi-Fi proxy off and remove the mitmproxy certificate. After that you can switch your VPN back on.",
        f,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_explain_mitm_and_vpn_and_follow_voice_rules() {
        let t = instructions("192.168.1.5").to_lowercase();
        assert!(t.contains("192.168.1.5 : 8080"));
        assert!(t.contains("vpn off") && t.contains("switch it back on"));
        assert!(t.contains("only exists while") && t.contains("authorization headers"));
        assert!(t.contains("all the phone's https traffic"));
        for bad in ["—", "automate", "bot", "bypass"] {
            assert!(!t.contains(bad), "{bad}");
        }
    }
}
