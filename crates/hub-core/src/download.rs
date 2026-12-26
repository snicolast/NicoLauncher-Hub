//! One file from the internet to the disk, for everything a task downloads:
//! a project's source, its libraries, the build kit.
//!
//! GitHub answers 503 now and then, for seconds or for a minute or two, so a
//! failure that can go away by itself is tried again after a wait that grows.
//! One that cannot (the file is not there, a rejected certificate, a full
//! disk) fails at once.

use crate::runner::Cancel;
use crate::{agent, err, http_error, Result};
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

/// Before each new attempt: two minutes in all.
const WAITS: [Duration; 5] = [secs(5), secs(10), secs(20), secs(35), secs(50)];
/// The same without a connection. Most likely the PC is offline, and its user
/// can do something about it: they are told soon.
const OFFLINE_WAITS: [Duration; 2] = [secs(3), secs(3)];

const fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Who downloads and how long it waits: the tests change both.
pub(crate) struct Client {
    pub agent: ureq::Agent,
    pub waits: Vec<Duration>,
    pub offline_waits: Vec<Duration>,
}

impl Client {
    pub fn new() -> Client {
        // No overall limit: only a connection that goes quiet for a minute fails
        Client { agent: agent(60), waits: WAITS.to_vec(), offline_waits: OFFLINE_WAITS.to_vec() }
    }
}

enum Failure {
    /// The server is overloaded or down, or the connection broke.
    Temporary(String),
    /// The name of the server could not be looked up, or there is no network.
    Offline(String),
    /// The same again would give the same.
    Final(String),
}

/// Downloads `url` to `to`, which is replaced. Nothing is left there when it
/// fails or is cancelled.
pub(crate) fn download(client: &Client, url: &str, to: &Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> Result<()> {
    let result = attempts(client, url, to, cancel, log);
    if result.is_err() {
        let _ = fs::remove_file(to);
    }
    result
}

fn attempts(client: &Client, url: &str, to: &Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> Result<()> {
    for attempt in 0.. {
        let got = once(&client.agent, url, to, cancel, log);
        if cancel.was_asked() {
            break;
        }
        let (message, waits) = match got {
            Ok(()) => return Ok(()),
            Err(Failure::Temporary(m)) => (sentence(m), &client.waits),
            Err(Failure::Offline(m)) => (sentence(m), &client.offline_waits),
            Err(Failure::Final(m)) => return Err(sentence(m)),
        };
        let Some(wait) = waits.get(attempt) else { return Err(message) };
        // The interface looks for "Trying again in" (PHASES in app.js)
        log(&format!("  {message} Trying again in {} s ({}/{})", wait.as_secs(), attempt + 2, waits.len() + 1));
        if !cancel.sleep(*wait) {
            break;
        }
    }
    Err("Cancelled.".into())
}

fn once(agent: &ureq::Agent, url: &str, to: &Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> std::result::Result<(), Failure> {
    const MB: u64 = 1024 * 1024;
    const REPORT_EVERY: u64 = 16 * MB;
    let resp = agent.get(url).call().map_err(|e| failure(url, e))?;
    let size = resp.header("Content-Length").and_then(|v| v.parse::<u64>().ok());
    let mut reader = resp.into_reader();
    let mut file = File::create(to).map_err(|e| Failure::Final(err("Could not write the download")(e)))?;
    let mut buf = vec![0u8; 256 * 1024];
    // A large download says how far it is
    let (mut done, mut next_report) = (0u64, REPORT_EVERY);
    while !cancel.was_asked() {
        let n = reader.read(&mut buf).map_err(|e| Failure::Temporary(err("The download was cut off")(e)))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| Failure::Final(err("Could not write the download")(e)))?;
        done += n as u64;
        if done >= next_report {
            match size {
                Some(size) => log(&format!("  {} of {} MB", done / MB, size / MB)),
                None => log(&format!("  {} MB", done / MB)),
            }
            next_report += REPORT_EVERY;
        }
    }
    Ok(())
}

fn failure(url: &str, e: ureq::Error) -> Failure {
    use ureq::ErrorKind::*;
    let io = e.source().and_then(|s| s.downcast_ref::<io::Error>());
    let certificate = io
        .and_then(|e| e.get_ref())
        .and_then(|e| e.downcast_ref::<rustls::Error>())
        .is_some_and(|e| matches!(e, rustls::Error::InvalidCertificate(_)));
    let no_network = io.is_some_and(|e| matches!(e.kind(), io::ErrorKind::NetworkUnreachable | io::ErrorKind::NetworkDown));
    let kind = match &e {
        ureq::Error::Status(429 | 500..=599, _) => Failure::Temporary,
        ureq::Error::Status(..) => Failure::Final,
        ureq::Error::Transport(_) if certificate => Failure::Final,
        ureq::Error::Transport(_) if no_network => Failure::Offline,
        ureq::Error::Transport(t) => match t.kind() {
            Dns => Failure::Offline,
            // Refused, no answer in time, or cut off before the file started
            ConnectionFailed | ProxyConnect | Io | BadStatus | BadHeader => Failure::Temporary,
            _ => Failure::Final,
        },
    };
    kind(http_error(url, e))
}

/// Another sentence follows it in the log and in the final message.
fn sentence(mut message: String) -> String {
    if !message.ends_with(['.', '!', '?']) {
        message.push('.');
    }
    message
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Straight to the local test server, whatever proxy the machine has set,
    /// and with next to no waiting.
    pub fn direct() -> Client {
        let ms = Duration::from_millis;
        Client {
            agent: ureq::AgentBuilder::new().try_proxy_from_env(false).build(),
            waits: vec![ms(1); WAITS.len()],
            offline_waits: vec![ms(1); OFFLINE_WAITS.len()],
        }
    }

    /// Answers each request on a local port with the next of `replies` (a
    /// status and a body), the last one for ever. Returns the URL and how
    /// many requests came.
    pub fn serve(replies: Vec<(u16, Vec<u8>)>) -> (String, Arc<AtomicUsize>) {
        serve_raw(
            replies
                .into_iter()
                .map(|(status, body)| {
                    let mut raw = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
                    raw.extend(body);
                    raw
                })
                .collect(),
        )
    }

    pub fn serve_raw(replies: Vec<Vec<u8>>) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/lib.zip", listener.local_addr().unwrap().port());
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        std::thread::spawn(move || {
            while let Ok((mut stream, _)) = listener.accept() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                    line.clear();
                }
                let n = seen.fetch_add(1, Ordering::SeqCst);
                let _ = stream.write_all(&replies[n.min(replies.len() - 1)]);
            }
        });
        (url, count)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{direct, serve, serve_raw};
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;
    use std::time::Instant;

    fn target(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("nl-download-{name}-{}", std::process::id()))
    }

    fn get(client: &Client, url: &str, to: &Path, cancel: &Cancel) -> (Result<()>, Vec<String>) {
        let mut log = Vec::new();
        let result = download(client, url, to, cancel, &mut |l| log.push(l.to_string()));
        (result, log)
    }

    #[test]
    fn waits_two_minutes_in_all() {
        assert_eq!(WAITS.iter().sum::<Duration>(), secs(120));
        assert!(WAITS.is_sorted());
    }

    #[test]
    fn a_server_that_comes_back() {
        let to = target("back");
        let (url, count) = serve(vec![(503, vec![]), (429, vec![]), (502, vec![]), (200, b"the file".to_vec())]);
        let (result, log) = get(&direct(), &url, &to, &Cancel::new());
        result.unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"the file");
        assert_eq!(count.load(Ordering::SeqCst), 4);
        assert_eq!(log[0], format!("  {url} answered 503. Trying again in 0 s (2/6)"));
        assert_eq!(log.len(), 3);
        fs::remove_file(&to).unwrap();
    }

    #[test]
    fn a_server_that_stays_down() {
        let to = target("down");
        let (url, count) = serve(vec![(503, vec![])]);
        let (result, _) = get(&direct(), &url, &to, &Cancel::new());
        assert_eq!(result.unwrap_err(), format!("{url} answered 503."));
        assert_eq!(count.load(Ordering::SeqCst), WAITS.len() + 1);
    }

    #[test]
    fn a_file_that_is_not_there_fails_at_once() {
        let to = target("404");
        let (url, count) = serve(vec![(404, vec![])]);
        let (result, log) = get(&direct(), &url, &to, &Cancel::new());
        assert_eq!(result.unwrap_err(), format!("{url} answered 404."));
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert!(log.is_empty());
    }

    #[test]
    fn a_download_cut_off_starts_again() {
        let to = target("cut");
        let half = b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nthe ".to_vec();
        let whole = b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nthe file".to_vec();
        // The second one breaks before it answers anything
        let (url, count) = serve_raw(vec![half, vec![], whole]);
        get(&direct(), &url, &to, &Cancel::new()).0.unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"the file");
        assert_eq!(count.load(Ordering::SeqCst), 3);
        fs::remove_file(&to).unwrap();
    }

    #[test]
    fn a_disk_that_cannot_be_written_fails_at_once() {
        let (url, count) = serve(vec![(200, b"the file".to_vec())]);
        let (result, _) = get(&direct(), &url, &target("nowhere").join("file"), &Cancel::new());
        assert!(result.unwrap_err().starts_with("Could not write the download"));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn no_connection_gives_up_sooner() {
        let (result, log) = get(&direct(), "http://nothing.invalid/x", &target("offline"), &Cancel::new());
        assert!(result.unwrap_err().starts_with("Could not reach "));
        assert_eq!(log.len(), OFFLINE_WAITS.len());
    }

    #[test]
    fn cancel_ends_a_wait() {
        let to = target("cancel");
        let (url, count) = serve(vec![(503, vec![])]);
        let client = Client { waits: vec![secs(60)], ..direct() };
        let cancel = Cancel::new();
        let started = Instant::now();
        let mut log = |_: &str| {
            // The wait has been announced: Cancel is pressed during it
            let cancel = cancel.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(200));
                cancel.cancel();
            });
        };
        let e = download(&client, &url, &to, &cancel, &mut log).unwrap_err();
        assert_eq!(e, "Cancelled.");
        assert!(started.elapsed() < secs(5), "{:?}", started.elapsed());
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert!(!to.exists());
    }
}
