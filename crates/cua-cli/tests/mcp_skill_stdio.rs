use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

#[test]
fn trajectory_progress_stays_out_of_mcp_stdout() {
    let dir = std::env::temp_dir().join(format!("cua-skill-stdio-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("steps.jsonl"),
        r#"{"index":0,"action":{"kind":"wait","ms":1}}"#,
    )
    .unwrap();
    let mut server = Command::new(env!("CARGO_BIN_EXE_cua-hub"))
        .args(["serve", "--tools", "super"])
        .current_dir(&dir)
        .env("CI", "1")
        .env("HOME", &dir)
        .env("CUA_HUB_AUTO_UPDATE", "0")
        .env("CUA_HUB_DB_PATH", ":memory:")
        .env("CUA_HUB_SKILLS_DIR", &dir)
        .env("CUA_MCP_AUDIT_LOG", "audit.jsonl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let calls = [
        json!({"action": "compile", "name": "demo", "run_dir": "."}),
        json!({"action": "run", "name": "demo", "dry_run": true}),
        json!({"action": "run", "name": "demo", "dry_run": false}),
    ];
    for (id, args) in calls.iter().enumerate() {
        let request = json!({
            "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": {"name": "skill", "arguments": args}
        });
        writeln!(server.stdin.as_mut().unwrap(), "{request}").unwrap();
    }
    let output = server.wait_with_output().unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut lines = stdout.lines();
    for id in 0..calls.len() {
        let response: Value = serde_json::from_str(lines.next().unwrap()).expect("JSON-RPC reply");
        assert_eq!(response["id"], id);
        assert_eq!(response["result"]["isError"], false);
    }
    assert!(
        lines.next().is_none(),
        "unexpected output after the replies"
    );
}
