use std::fs;
use std::process::Command;

use serde_json::{json, Value};

#[test]
fn recorded_skill_parameters_only_replace_action_payloads() {
    let dir = std::env::temp_dir().join(format!("cua-skill-compile-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("steps.jsonl"),
        r#"{"action":{"kind":"type","text":"type"}}
{"action":{"kind":"key","combo":"ctrl+left"}}
{"action":{"kind":"click","at":{"x":1,"y":2},"button":"left"}}
{"action":{"kind":"set_element_value","window_id":1,"index":2,"text":"type"}}
{"action":{"kind":"run_command","command":"echo bash","shell":"bash"}}
"#,
    )
    .unwrap();

    let skill = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_cua-hub"))
            .current_dir(&dir)
            .env("CUA_HUB_SKILLS_DIR", dir.join("skills"))
            .arg("skill")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    skill(&[
        "compile",
        "demo",
        "--run-dir",
        ".",
        "--param",
        "field=type",
        "--param",
        "arrow=left",
        "--param",
        "word=bash",
        "--param",
        "unused=click",
    ]);
    let saved: Value = serde_json::from_str(&skill(&["inspect", "demo"])).unwrap();
    assert_eq!(saved["params"], json!(["arrow", "field", "word"]));
    let steps = &saved["steps"];
    assert_eq!(steps[0]["action"]["kind"], "type");
    assert_eq!(steps[0]["action"]["text"], "{{field}}");
    assert_eq!(steps[1]["action"]["combo"], "ctrl+{{arrow}}");
    assert_eq!(steps[2]["action"]["button"], "left");
    assert_eq!(steps[3]["action"]["text"], "{{field}}");
    assert_eq!(steps[4]["action"]["shell"], "bash");
    assert_eq!(steps[4]["action"]["command"], "echo {{word}}");

    let preview = skill(&[
        "run",
        "demo",
        "--dry-run",
        "--var",
        "field=invoice",
        "--var",
        "arrow=right",
        "--var",
        "word=hello",
    ]);
    assert!(preview.contains("type \"invoice\""));
    assert!(preview.contains("ctrl+right"));
    assert!(preview.contains("echo hello"));
    fs::remove_dir_all(dir).unwrap();
}
