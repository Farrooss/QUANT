//! Internet speed test against Cloudflare's public endpoint, shared by both apps.
use crate::engine::{self, Result};
use eframe::egui::Ui;
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::SeqCst},
    },
    thread,
    time::Duration,
};

const HOST: &str = "https://speed.cloudflare.com";
// Cloudflare refuses 100 MB in one request.
const DOWN: usize = 50_000_000;
const UP: usize = 25_000_000;

#[derive(Clone, Default)]
struct State {
    running: bool,
    /// Ping in ms, download and upload in Mbps.
    values: [Option<f64>; 3],
    error: String,
}
#[derive(Default)]
pub struct Test {
    state: Arc<Mutex<State>>,
    cancel: Arc<AtomicBool>,
}

fn curl(args: &[&str], upload: usize, cancel: &AtomicBool) -> Result<String> {
    let mut command = engine::hidden(Command::new(crate::split::system_curl_tar()?.0));
    command
        .args(["-sS", "--fail", "--connect-timeout", "8", "--max-time", "8"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if upload > 0 {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().map_err(|e| format!("curl: {e}"))?;
    if let Some(mut pipe) = child.stdin.take() {
        thread::spawn(move || {
            let _ = pipe.write_all(&vec![0; upload]);
        });
    }
    let status = loop {
        if cancel.load(SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("cancelled".into());
        }
        if let Some(status) = child.try_wait().map_err(engine::err)? {
            break status;
        }
        thread::sleep(Duration::from_millis(40));
    };
    let mut out = String::new();
    let mut error = String::new();
    let _ = child.stdout.unwrap().read_to_string(&mut out);
    let _ = child.stderr.unwrap().read_to_string(&mut error);
    // 28 = the time limit. A slow line does not finish and is measured by what it moved.
    if status.success() || (status.code() == Some(28) && mbps(&out).is_some()) {
        Ok(out)
    } else {
        Err(error.lines().next().unwrap_or("curl").trim().to_owned())
    }
}

/// "bytes total start" as printed by curl.
fn mbps(out: &str) -> Option<f64> {
    let v: Vec<f64> = out.split_whitespace().map_while(|v| v.parse().ok()).collect();
    let [bytes, total, start] = v[..] else {
        return None;
    };
    (bytes > 0. && start > 0. && total > start).then(|| bytes * 8. / 1e6 / (total - start))
}
/// The first request also opens the connection, so only the later ones count.
fn ping(out: &str) -> Option<f64> {
    out.split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse::<f64>().ok())
        .reduce(f64::min)
        .map(|v| v * 1000.)
}

fn measure(step: usize, cancel: &AtomicBool) -> Result<f64> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let value = match step {
        0 => {
            let url = format!("{HOST}/__down?bytes=0");
            let mut args = vec!["-w", "%{time_starttransfer}\n"];
            for _ in 0..7 {
                args.extend(["-o", null, &url]);
            }
            ping(&curl(&args, 0, cancel)?)
        }
        1 => {
            let url = format!("{HOST}/__down?bytes={DOWN}");
            let format = "%{size_download} %{time_total} %{time_starttransfer}";
            mbps(&curl(&["-o", null, "-w", format, &url], 0, cancel)?)
        }
        _ => {
            let url = format!("{HOST}/__up");
            let format = "%{size_upload} %{time_total} %{time_pretransfer}";
            let args = ["-o", null, "-w", format, "-H", "Expect:", "--data-binary", "@-", &url];
            mbps(&curl(&args, UP, cancel)?)
        }
    };
    value.ok_or_else(|| "speed.cloudflare.com".into())
}

impl Test {
    fn start(&mut self) {
        // A new flag, so a cancelled run can never continue into this one.
        self.cancel = Default::default();
        self.state = Arc::new(Mutex::new(State {
            running: true,
            ..Default::default()
        }));
        let (state, cancel) = (self.state.clone(), self.cancel.clone());
        thread::spawn(move || {
            for step in 0..3 {
                match measure(step, &cancel) {
                    Ok(v) => state.lock().unwrap().values[step] = Some(v),
                    Err(e) => {
                        state.lock().unwrap().error = e;
                        break;
                    }
                }
            }
            state.lock().unwrap().running = false;
        });
    }
    pub fn stop(&mut self) {
        self.cancel.store(true, SeqCst);
        self.state.lock().unwrap().running = false;
    }
    /// Example values for the interface tests, which never touch the network.
    pub fn demo(&mut self) {
        self.state.lock().unwrap().values = [Some(18.), Some(94.2), Some(21.7)];
    }
    /// `button` draws the main button in the style of the calling app.
    pub fn ui(&mut self, ui: &mut Ui, en: bool, button: impl Fn(&mut Ui, &str) -> bool) {
        let t = |cs: &'static str, en_text: &'static str| if en { en_text } else { cs };
        let state = self.state.lock().unwrap().clone();
        ui.label(t(
            "Měří se přes server Cloudflare. Jeden test přenese až 75 MB.",
            "Measured with a Cloudflare server. One test uses up to 75 MB.",
        ));
        ui.add_space(6.);
        let rows = [
            ("Ping", "ms"),
            (t("Stahování", "Download"), "Mbps"),
            (t("Odesílání", "Upload"), "Mbps"),
        ];
        ui.columns(3, |cols| {
            for (i, (name, unit)) in rows.into_iter().enumerate() {
                let value = match state.values[i] {
                    Some(v) if i == 0 || v >= 100. => format!("{v:.0} {unit}"),
                    Some(v) => format!("{v:.1} {unit}"),
                    None if state.running && (i == 0 || state.values[i - 1].is_some()) => {
                        t("Měřím…", "Testing…").into()
                    }
                    None => "–".into(),
                };
                cols[i].label(name);
                cols[i].heading(value);
            }
        });
        ui.add_space(6.);
        if !state.error.is_empty() {
            ui.label(format!("{} {}", t("Test se nepovedl.", "The test failed."), state.error));
        }
        if state.running {
            if button(ui, t("Zrušit", "Cancel")) {
                self.stop();
            }
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        } else if button(ui, t("Spustit test", "Start test")) {
            self.start();
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_curl_numbers() {
        // 10 MB in one second after the first byte.
        assert_eq!(mbps("10000000 1.5 0.5"), Some(80.));
        assert_eq!(mbps("0 8.0 0.0"), None);
        assert_eq!(mbps("nonsense"), None);
        assert_eq!(ping("0.300\n0.040\n0.032\n").map(f64::round), Some(32.));
        assert_eq!(ping("0.300\n"), None);
    }
    #[test]
    #[ignore = "uses the internet"]
    fn measures_this_connection() {
        let cancel = AtomicBool::new(false);
        let v: Vec<_> = (0..3).map(|i| measure(i, &cancel).unwrap()).collect();
        println!("{v:?}");
        assert!(v.iter().all(|v| *v > 0.));
        let mut test = Test::default();
        test.start();
        thread::sleep(Duration::from_millis(300));
        test.stop();
        assert!(!test.state.lock().unwrap().running);
    }
}
