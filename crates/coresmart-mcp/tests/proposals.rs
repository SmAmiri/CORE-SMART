//! Kernel tests: MCP writes only create M2 proposals; nothing is applied.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use coresmart_core::audit::{AuditLog, EventKind};
use coresmart_core::proposal::{sha256_hex, workspace_dir, Origin, ProposedEdit, Status, Store};
use coresmart_core::MANIFEST_FILE;
use coresmart_core::{BoardProfileSelection, ProfileState};
use coresmart_mcp::protocol::handle_line;
use coresmart_mcp::tools::{call, list, ToolError};
use coresmart_mcp::Server;
use serde_json::{json, Value};
use tempfile::{tempdir, TempDir};

const TABLE: &str =
    "# Decisions\n\n| Date | Decision |\n| --- | --- |\n| 2026-01-01 | First |\n\nTail\n";
const ROW: &str = "| 2026-12-02 | Second |";
const STATUS_TABLE: &str = "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Beta | done |\n";

struct Fixture {
    _dir: TempDir,
    root: PathBuf,
    data: PathBuf,
    target: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("atlas");
    fs::create_dir_all(root.join("control")).unwrap();
    let target = root.join("control/decisions.md");
    fs::write(&target, TABLE).unwrap();
    fs::write(
        root.join(MANIFEST_FILE),
        r#"schema = "coresmart/workspace@1"

[project]
name = "Atlas"

[bindings.decisions]
kind = "table"
file = "control/decisions.md"
append = true
"#,
    )
    .unwrap();
    let data = dir.path().join("CORE-SMART Data");
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let relative = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(relative, fs::read(path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn create_args(fixture: &Fixture) -> Value {
    json!({
        "root": fixture.root.to_str().unwrap(),
        "data_dir": fixture.data.to_str().unwrap(),
        "binding": "decisions",
        "content": ROW,
    })
}

fn create(fixture: &Fixture) -> Value {
    call("create_proposal", &create_args(fixture)).unwrap()
}

#[test]
fn list_advertises_a_proposal_only_write_tool() {
    let tools = list();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();

    assert_eq!(
        names,
        vec!["workspace_inspect", "binding_entries", "create_proposal"]
    );
    assert!(tools[2]["description"]
        .as_str()
        .unwrap()
        .contains("never applies"));
    assert!(names.iter().all(|name| !name.contains("apply")));
}

#[test]
fn create_proposal_writes_only_into_the_review_queue() {
    let fixture = fixture();
    let before = snapshot(&fixture.root);

    let result = create(&fixture);

    assert_eq!(result["status"], "pending");
    assert_eq!(result["origin"], "ai");
    assert_eq!(result["applied"], false);
    let id = result["id"].as_str().unwrap();
    let dir = workspace_dir(&fixture.data, &fixture.root).unwrap();
    let proposal = Store::new(dir.clone()).get(id).unwrap().unwrap();
    assert_eq!(proposal.origin, Origin::Ai);
    assert_eq!(proposal.status, Status::Pending);
    assert_eq!(proposal.binding, "decisions");
    assert_eq!(
        proposal.base_hash,
        sha256_hex(&fs::read(&fixture.target).unwrap())
    );
    let events = AuditLog::new(dir).read_all().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, EventKind::Proposed);
    assert_eq!(snapshot(&fixture.root), before);
}

#[test]
fn create_proposal_never_applies_the_change() {
    let fixture = fixture();
    let original = fs::read(&fixture.target).unwrap();

    create(&fixture);

    assert_eq!(fs::read(&fixture.target).unwrap(), original);
    assert!(!String::from_utf8(fs::read(&fixture.target).unwrap())
        .unwrap()
        .contains(ROW));
    let dir = workspace_dir(&fixture.data, &fixture.root).unwrap();
    let events = AuditLog::new(dir).read_all().unwrap();
    assert!(events.iter().all(|event| event.kind != EventKind::Applied));
}

#[test]
fn data_dir_inside_the_workspace_is_rejected() {
    let fixture = fixture();
    let before = snapshot(&fixture.root);
    let mut args = create_args(&fixture);
    args["data_dir"] = json!(fixture.root.join("CORE-SMART Data").to_str().unwrap());

    let result = call("create_proposal", &args);

    assert!(matches!(result, Err(ToolError::InvalidArgs(_))));
    assert_eq!(snapshot(&fixture.root), before);
}

#[test]
fn unsupported_binding_kind_is_rejected_without_a_proposal() {
    let fixture = fixture();
    let mut args = create_args(&fixture);
    args["binding"] = json!("missing");

    assert!(call("create_proposal", &args).is_err());
    assert_eq!(
        fs::read_dir(&fixture.data)
            .ok()
            .map(|entries| entries.count()),
        None
    );
}

#[test]
fn create_proposal_via_jsonrpc_returns_a_tool_result() {
    let fixture = fixture();
    let line = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {"name": "create_proposal", "arguments": create_args(&fixture)},
    })
    .to_string();

    let response: Value = serde_json::from_str(&handle_line(&line).unwrap()).unwrap();

    assert_eq!(response["result"]["isError"], false);
    let text = response["result"]["content"][0]["text"].as_str().unwrap();
    let result: Value = serde_json::from_str(text).unwrap();
    assert!(result["id"].is_string());
    assert_eq!(result["applied"], false);
}

#[test]
fn transport_requires_a_token_for_proposal_writes() {
    let fixture = fixture();
    let server = Server::start().unwrap();
    let arguments = create_args(&fixture);
    let args = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {"name": "create_proposal", "arguments": arguments},
    })
    .to_string();
    let request = format!(
        "POST /messages?session=none HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{args}",
        args.len()
    );
    let mut stream = TcpStream::connect(server.addr()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream.write_all(request.as_bytes()).unwrap();

    let mut answer = [0u8; 64];
    let read = stream.read(&mut answer).unwrap_or(0);
    let answer = String::from_utf8_lossy(&answer[..read]);

    assert!(answer.contains("401"));
    assert!(!fixture.data.exists());
}

fn profile_fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("plain-folder");
    fs::create_dir_all(&root).unwrap();
    let target = root.join("tasks.md");
    fs::write(&target, STATUS_TABLE).unwrap();
    let data = dir.path().join("CORE-SMART Data");
    let selection = BoardProfileSelection {
        relative: "tasks.md".to_string(),
        line: 1,
        status_header: "Status".to_string(),
        title_header: "Task".to_string(),
        id_header: None,
    };
    let manifest = coresmart_core::profile::manifest_from_selection(&root, &selection).unwrap();
    let body = coresmart_core::profile::to_text(&manifest).unwrap();
    coresmart_core::profile::save(&root, &data, &body).unwrap();
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

fn profile_fixture_duplicate() -> Fixture {
    let f = profile_fixture();
    fs::write(
        &f.target,
        "| Task | Status |\n| --- | --- |\n| Alpha | open |\n| Alpha | open |\n",
    )
    .unwrap();
    f
}

fn structured_args(f: &Fixture, row: usize, value: &str, reason: &str) -> Value {
    json!({
        "root": f.root.to_str().unwrap(),
        "data_dir": f.data.to_str().unwrap(),
        "binding": "board",
        "row": row,
        "value": value,
        "reason": reason,
    })
}

#[test]
fn ai_status_proposal_from_a_profile_carries_edit_and_reason() {
    let f = profile_fixture();
    let before = snapshot(&f.root);

    let result = call(
        "create_proposal",
        &structured_args(&f, 1, "done", "AI review"),
    )
    .unwrap();

    assert_eq!(result["origin"], "ai");
    assert_eq!(result["edit_kind"], "set_cell");
    assert_eq!(result["reason"], "AI review");
    assert_eq!(result["applied"], false);
    let raw = result.to_string();
    assert!(!raw.contains(f.root.to_string_lossy().as_ref()));
    let id = result["id"].as_str().unwrap();
    let proposal = Store::new(workspace_dir(&f.data, &f.root).unwrap())
        .get(id)
        .unwrap()
        .unwrap();
    assert_eq!(proposal.reason, "AI review");
    assert!(matches!(proposal.edit, Some(ProposedEdit::SetCell { .. })));
    let events = AuditLog::new(workspace_dir(&f.data, &f.root).unwrap())
        .read_all()
        .unwrap();
    assert_eq!(events[0].origin, Origin::Ai);
    assert_eq!(events[0].kind, EventKind::Proposed);
    assert_eq!(snapshot(&f.root), before);
}

#[test]
fn a_missing_reason_is_refused_without_a_proposal() {
    let f = profile_fixture();
    let mut args = structured_args(&f, 1, "done", "fine");
    args.as_object_mut().unwrap().remove("reason");

    assert!(call("create_proposal", &args).is_err());
    assert_eq!(snapshot(&f.root).len(), 1);
}

#[test]
fn a_non_table_binding_is_refused() {
    let fixture = fixture();
    let mut args = structured_args(&fixture, 1, "done", "fine");
    args["binding"] = json!("decisions");

    assert!(call("create_proposal", &args).is_err());
}

#[test]
fn stale_and_ambiguous_surfaces_fail_without_writing() {
    let stale = profile_fixture();
    fs::write(
        stale.root.join("tasks.md"),
        TABLE.replace("Status", "State"),
    )
    .unwrap();
    let before = fs::read(stale.root.join("tasks.md")).unwrap();
    assert!(call(
        "create_proposal",
        &structured_args(&stale, 1, "done", "fine")
    )
    .is_err());
    assert_eq!(fs::read(stale.root.join("tasks.md")).unwrap(), before);

    let ambiguous = profile_fixture_duplicate();
    let before = fs::read(ambiguous.root.join("tasks.md")).unwrap();
    assert!(call(
        "create_proposal",
        &structured_args(&ambiguous, 1, "done", "fine")
    )
    .is_err());
    assert_eq!(fs::read(ambiguous.root.join("tasks.md")).unwrap(), before);
}

#[test]
fn workspace_inspect_uses_the_external_profile() {
    let f = profile_fixture();
    let resolution = coresmart_core::profile::try_resolve(&f.root, &f.data)
        .unwrap()
        .unwrap();
    assert_eq!(resolution.state, ProfileState::Active);
    let args = json!({
        "root": f.root.to_str().unwrap(),
        "data_dir": f.data.to_str().unwrap(),
    });
    let result = call("workspace_inspect", &args).unwrap();
    assert_eq!(result["bindings"][0]["id"], "board");
    assert!(!result
        .to_string()
        .contains(f.root.to_string_lossy().as_ref()));
}

fn frontmatter_profile_fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let root = dir.path().join("plain-folder");
    fs::create_dir_all(root.join("notes")).unwrap();
    let target = root.join("notes/task.md");
    fs::write(&target, "---\ntitle: Alpha\nstatus: open\n---\n").unwrap();
    fs::write(root.join("notes/second.md"), "---\nstatus: doing\n---\n").unwrap();
    let data = dir.path().join("CORE-SMART Data");
    let selection = coresmart_core::FrontMatterProfileSelection {
        key: "status".to_string(),
        glob: Some("notes/*.md".to_string()),
        title_key: Some("title".to_string()),
    };
    let addition =
        coresmart_core::profile::manifest_from_frontmatter_selection(&root, &selection).unwrap();
    let manifest = coresmart_core::profile::merge_saved(&root, &data, addition).unwrap();
    let body = coresmart_core::profile::to_text(&manifest).unwrap();
    coresmart_core::profile::save(&root, &data, &body).unwrap();
    Fixture {
        _dir: dir,
        root,
        data,
        target,
    }
}

#[test]
fn ai_frontmatter_proposal_from_a_profile_carries_edit_and_reason() {
    let f = frontmatter_profile_fixture();
    let before = snapshot(&f.root);
    let args = json!({
        "root": f.root.to_str().unwrap(),
        "data_dir": f.data.to_str().unwrap(),
        "binding": "board-frontmatter",
        "file": "notes/task.md",
        "value": "done",
        "reason": "AI review",
    });

    let result = call("create_proposal", &args).unwrap();

    assert_eq!(result["origin"], "ai");
    assert_eq!(result["edit_kind"], "set_front_matter");
    assert_eq!(result["reason"], "AI review");
    assert_eq!(result["applied"], false);
    let raw = result.to_string();
    assert!(!raw.contains(f.root.to_string_lossy().as_ref()));
    let id = result["id"].as_str().unwrap();
    let proposal = Store::new(workspace_dir(&f.data, &f.root).unwrap())
        .get(id)
        .unwrap()
        .unwrap();
    assert_eq!(proposal.reason, "AI review");
    assert!(matches!(
        proposal.edit,
        Some(ProposedEdit::SetFrontMatter { .. })
    ));
    let events = AuditLog::new(workspace_dir(&f.data, &f.root).unwrap())
        .read_all()
        .unwrap();
    assert_eq!(events[0].origin, Origin::Ai);
    assert_eq!(events[0].kind, EventKind::Proposed);
    assert_eq!(snapshot(&f.root), before);
}
