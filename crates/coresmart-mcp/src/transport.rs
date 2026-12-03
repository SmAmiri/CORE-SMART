//! Loopback HTTP/SSE transport with a per-process bearer token (ADR-0017).
//!
//! The token is generated from OS randomness, held only in memory and printed
//! once at startup. Nothing is persisted and no non-loopback address is bound.

use std::collections::HashMap;
use std::fmt::{self, Debug, Display, Formatter};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::protocol;

const LOOPBACK: &str = "127.0.0.1:0";
type Sessions = Arc<Mutex<HashMap<String, Sender<String>>>>;
type StopFlag = Arc<AtomicBool>;

pub struct AuthToken {
    value: String,
}

impl AuthToken {
    pub fn generate() -> Self {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes).expect("OS randomness is required for the MCP token");
        Self { value: hex(&bytes) }
    }

    pub fn expose(&self) -> &str {
        &self.value
    }
}

impl Display for AuthToken {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

impl Debug for AuthToken {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub struct Server {
    addr: SocketAddr,
    token: AuthToken,
    stop: StopFlag,
    sessions: Sessions,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    pub fn start() -> io::Result<Self> {
        let listener = TcpListener::bind(LOOPBACK)?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let token = AuthToken::generate();
        eprintln!("MCP token (printed once): {}", token.expose());

        let stop = Arc::new(AtomicBool::new(false));
        let sessions: Sessions = Arc::new(Mutex::new(HashMap::new()));
        let stop_thread = stop.clone();
        let sessions_thread = sessions.clone();
        let token_thread = token.expose().to_string();
        let thread = thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let sessions = sessions_thread.clone();
                        let stop = stop_thread.clone();
                        let token = token_thread.clone();
                        thread::spawn(move || handle_connection(stream, &token, sessions, stop));
                    }
                    Err(source) if source.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25));
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            addr,
            token,
            stop,
            sessions,
            thread: Some(thread),
        })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn token(&self) -> &AuthToken {
        &self.token
    }

    pub fn stop(&mut self) {
        if !self.stop.swap(true, Ordering::Relaxed) {
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
        self.sessions
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .clear();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn handle_connection(mut stream: TcpStream, token: &str, sessions: Sessions, stop: StopFlag) {
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .ok();
    let Some(headers) = read_headers(&mut stream) else {
        return;
    };
    let first = headers.lines().next().unwrap_or("");
    if !authorized(&headers, token) {
        let _ = write_http(&mut stream, "401 Unauthorized", "unauthorized");
        return;
    }
    if first.starts_with("GET /sse") {
        serve_events(stream, sessions, stop);
    } else if first.starts_with("POST /messages") {
        let length = content_length(&headers).unwrap_or(0);
        let mut body = vec![0u8; length];
        if stream.read_exact(&mut body).is_err() {
            return;
        }
        let session = first
            .split("session=")
            .nth(1)
            .and_then(|value| value.split_whitespace().next())
            .map(str::to_string);
        let sender = session.and_then(|id| {
            sessions
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .get(&id)
                .cloned()
        });
        let Some(sender) = sender else {
            let _ = write_http(&mut stream, "404 Not Found", "unknown session");
            return;
        };
        if let Some(response) = protocol::handle_line(&String::from_utf8_lossy(&body)) {
            let _ = sender.send(response);
        }
        let _ = write_http(&mut stream, "202 Accepted", "");
    } else {
        let _ = write_http(&mut stream, "404 Not Found", "unknown endpoint");
    }
}

fn serve_events(mut stream: TcpStream, sessions: Sessions, stop: StopFlag) {
    let mut bytes = [0u8; 8];
    getrandom::getrandom(&mut bytes).expect("OS randomness is required for a session id");
    let session = hex(&bytes);
    let (sender, receiver): (Sender<String>, Receiver<String>) = mpsc::channel();
    sessions
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .insert(session.clone(), sender);

    let headers = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";
    let endpoint = format!("event: endpoint\ndata: /messages?session={session}\n\n");
    let open = stream
        .write_all(headers.as_bytes())
        .and_then(|()| stream.write_all(endpoint.as_bytes()));
    if open.is_err() {
        sessions
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .remove(&session);
        return;
    }

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match receiver.recv_timeout(Duration::from_millis(100)) {
            Ok(response) => {
                let event = format!("event: message\ndata: {response}\n\n");
                if stream.write_all(event.as_bytes()).is_err() {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    sessions
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .remove(&session);
}

fn read_headers(stream: &mut TcpStream) -> Option<String> {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    while bytes.len() < 65_536 {
        match stream.read(&mut byte) {
            Ok(0) => return None,
            Ok(_) => bytes.push(byte[0]),
            Err(source) if source.kind() == io::ErrorKind::WouldBlock => continue,
            Err(_) => return None,
        }
        if bytes.ends_with(b"\r\n\r\n") {
            return String::from_utf8(bytes).ok();
        }
    }
    None
}

fn authorized(headers: &str, token: &str) -> bool {
    let expected = format!("Bearer {token}");
    headers
        .lines()
        .skip(1)
        .any(|line| match line.split_once(':') {
            Some((name, value)) => {
                name.trim().eq_ignore_ascii_case("Authorization") && value.trim() == expected
            }
            None => false,
        })
}

fn content_length(headers: &str) -> Option<usize> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.trim().eq_ignore_ascii_case("Content-Length") {
            value.trim().parse().ok()
        } else {
            None
        }
    })
}

fn write_http(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())
}
