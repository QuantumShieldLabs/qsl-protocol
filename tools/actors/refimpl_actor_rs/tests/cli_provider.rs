use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

fn request(name: &str, op: &str, params: Value) -> Value {
    let mut actor = Command::new(env!("CARGO_BIN_EXE_refimpl_actor"))
        .args(["--ci", "--name", name])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request = json!({"id": op, "op": op, "params": params});
    writeln!(actor.stdin.take().unwrap(), "{request}").unwrap();
    let output = actor.wait_with_output().unwrap();
    assert!(output.status.success());
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(reply["id"], op);
    assert_eq!(reply["ok"], true);
    reply["result"].clone()
}

#[test]
fn ci_actors_exchange_handshake_messages_over_jsonl() {
    for suite in ["Suite-1", "Suite-1B"] {
        let init = request("impl_a", "handshake_init", json!({"suite": suite}));
        let msg1 = init["msg1_b64"].as_str().unwrap();
        assert!(!msg1.is_empty());
        let response = request("impl_b", "handshake_respond", json!({"msg1_b64": msg1}));
        assert!(!response["msg2_b64"].as_str().unwrap().is_empty());
    }
}
