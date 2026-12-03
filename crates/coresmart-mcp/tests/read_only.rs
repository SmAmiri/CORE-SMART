//! Kernel tests: loopback MCP stays read-only and token-protected.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

use coresmart_mcp::protocol::handle_line;
use coresmart_mcp::tools::{call, list};
use coresmart_mcp::{AuthToken, Server};
use serde_json::{json, Value};
use tempfile::tempdir;

fn rpc(method: &str, params: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    })
    .to_string();
    let response = handle_line(&line).expect("request must get a response");
    serde_json::from_str(&response).unwrap()
}

fn workspace(root: &Path) {
    fs::create_dir_all(root.join("notes")).unwrap();
    fs::write(
        root.join("coresmart.toml"),
        r#"schema = "coresmart/workspace@1"
[project]
name = "Synthetic project"
lang = "fa"
[bindings.decisions]
kind = "folder"
path = "notes"
glob = "*.md"
"#,
    )
    .unwrap();
    fs::write(
        root.join("notes").join("one.md"),
        "---\ntitle: First note\ndate: 2026-12-03\n---\nBody\n",
    )
    .unwrap();
}

fn read_until(stream: &mut TcpStream, marker: &str) -> String {
    let mut out = String::new();
    let mut byte = [0u8; 1];
    while !out.contains(marker) {
        match stream.read(&mut byte) {
            Ok(0) | Err(_) => break,
            Ok(_) => out.push(byte[0] as char),
        }
    }
    out
}

#[test]
fn initialize_advertises_only_the_tools_capability() {
    let response = rpc("initialize", json!({}));

    assert_eq!(response["result"]["serverInfo"]["name"], "coresmart-mcp");
    let capabilities = response["result"]["capabilities"].as_object().unwrap();
    assert!(capabilities.contains_key("tools"));
    assert!(!capabilities.contains_key("write"));
}

#[test]
fn tools_list_separates_read_tools_from_the_proposal_tool() {
    let tools = list();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();

    assert_eq!(
        names,
        vec!["workspace_inspect", "binding_entries", "create_proposal"]
    );
    let response = rpc("tools/list", json!({}));
    assert_eq!(response["result"]["tools"].as_array().unwrap().len(), 3);
    let read_tools = &names[..2];
    assert!(read_tools.iter().all(|name| !name.contains("apply")));
    assert!(read_tools.iter().all(|name| !name.contains("proposal")));
    assert!(read_tools.iter().all(|name| !name.contains("write")));
}

#[test]
fn unknown_method_and_unknown_tool_are_rejected() {
    let method = rpc("workspace.write", json!({}));
    assert_eq!(method["error"]["code"], -32601);

    let tool = rpc(
        "tools/call",
        json!({"name": "apply_proposal", "arguments": {}}),
    );
    assert_eq!(tool["error"]["code"], -32602);
}

#[test]
fn workspace_inspect_reads_the_manifest_without_leaking_absolute_paths() {
    let dir = tempdir().unwrap();
    workspace(dir.path());
    let before: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();

    let result = call(
        "workspace_inspect",
        &json!({"root": dir.path().to_str().unwrap()}),
    )
    .unwrap();
    let text = result.to_string();

    assert!(text.contains("Synthetic project"));
    assert!(text.contains("decisions"));
    assert!(!text.contains(dir.path().to_str().unwrap()));
    let after: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(before.len(), after.len());
}

#[test]
fn binding_entries_returns_relative_files_only() {
    let dir = tempdir().unwrap();
    workspace(dir.path());

    let result = call(
        "binding_entries",
        &json!({"root": dir.path().to_str().unwrap(), "binding": "decisions"}),
    )
    .unwrap();
    let text = result.to_string();

    assert!(text.contains("notes/one.md"));
    assert!(text.contains("First note"));
    assert!(!text.contains(dir.path().to_str().unwrap()));
}

#[test]
fn token_is_random_per_process_and_never_shown_by_display() {
    let first = AuthToken::generate();
    let second = AuthToken::generate();

    assert_ne!(first.expose(), second.expose());
    assert_eq!(first.expose().len(), 64);
    assert_eq!(format!("{first}"), "<redacted>");
    assert!(!format!("{first:?}").contains(first.expose()));
}

#[test]
fn server_binds_loopback_and_rejects_requests_without_a_token() {
    let server = Server::start().unwrap();
    assert!(server.addr().ip().is_loopback());

    let mut stream = TcpStream::connect(server.addr()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream
        .write_all(b"GET /sse HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();

    assert!(read_until(&mut stream, "\r\n\r\n").contains("401"));
}

#[test]
fn authorized_sse_stream_delivers_jsonrpc_responses() {
    let server = Server::start().unwrap();
    let token = server.token().expose();
    let mut events = TcpStream::connect(server.addr()).unwrap();
    events
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let get =
        format!("GET /sse HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\n\r\n");
    events.write_all(get.as_bytes()).unwrap();

    let headers = read_until(&mut events, "\r\n\r\n");
    assert!(headers.contains("text/event-stream"));
    let endpoint = read_until(&mut events, "\n\n");
    let data = endpoint
        .lines()
        .find(|line| line.starts_with("data: "))
        .expect("endpoint event");
    let session = data
        .trim_start_matches("data: ")
        .split("session=")
        .nth(1)
        .expect("session id")
        .trim();

    let body = json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "ping",
        "params": {},
    })
    .to_string();
    let post = format!(
        "POST /messages?session={session} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut request = TcpStream::connect(server.addr()).unwrap();
    request
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    request.write_all(post.as_bytes()).unwrap();
    assert!(read_until(&mut request, "\r\n\r\n").contains("202"));

    let message = read_until(&mut events, "\n\n");
    let data = message
        .lines()
        .find(|line| line.starts_with("data: "))
        .expect("message event");
    let response: Value = serde_json::from_str(data.trim_start_matches("data: ").trim()).unwrap();
    assert_eq!(response["id"], 7);
    assert!(response["result"].is_object());
}

#[test]
fn wrong_token_is_rejected_on_the_message_endpoint() {
    let server = Server::start().unwrap();
    let body = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}";
    let post = format!(
        "POST /messages?session=none HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer wrong\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );

    let mut stream = TcpStream::connect(server.addr()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream.write_all(post.as_bytes()).unwrap();

    assert!(read_until(&mut stream, "\r\n\r\n").contains("401"));
}
