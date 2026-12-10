//! The MCP Apps surface's protocol proof (SEP-1865).
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a scratch store:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the profile view must be listable and readable as a
//!   `ui://` resource with the Apps MIME type, and
//!   `get_profile` must carry the `_meta.ui.resourceUri` link
//!   on its tools/list definition.
//! - Session B withholds the extension: `get_profile` must
//!   still return the complete profile as ordinary text —
//!   byte-identical to session A's text. The App is an
//!   enhancement, never the only path.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal from the handler, and a URI-less read is refused
//! at the era guard. (The markup-payload escape is unit-tested
//! in `src/app.rs`.)

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

const MODERN: &str = "2026-07-28";
const PROFILE_URI: &str = "ui://eigenstyle/voice-profile";
const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

fn meta(client_capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientInfo": {"name": "apps-proof", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": client_capabilities
    })
}

fn ui_caps() -> Value {
    json!({"io.modelcontextprotocol/ui": {"mimeTypes": [APP_MIME_TYPE]}})
}

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
    caps: Value,
}

impl Client {
    fn spawn(home: &PathBuf, caps: Value) -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_eigenstyle"))
            .arg("--home")
            .arg(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn eigenstyle");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        Client {
            child,
            stdin,
            stdout,
            next_id: 0,
            caps,
        }
    }

    fn send_raw(&mut self, line: &str) -> Option<Value> {
        self.stdin.write_all(line.as_bytes()).expect("write");
        self.stdin.write_all(b"\n").expect("write nl");
        self.stdin.flush().expect("flush");
        let mut buf = String::new();
        let n = self.stdout.read_line(&mut buf).expect("read");
        if n == 0 {
            None
        } else {
            Some(serde_json::from_str(&buf).expect("response is json"))
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let mut params = params;
        params
            .as_object_mut()
            .expect("params object")
            .insert("_meta".to_string(), meta(self.caps.clone()));
        self.next_id += 1;
        let id = self.next_id;
        let response = self
            .send_raw(
                &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
                    .to_string(),
            )
            .expect("response");
        assert_eq!(response["id"], id, "response id matches request id");
        response
    }

    fn discover(&mut self) -> Value {
        let response = self.call("server/discover", json!({}));
        assert!(
            response.get("result").is_some(),
            "discover failed: {response}"
        );
        response["result"].clone()
    }

    /// The raw text result of get_profile — the degradation
    /// comparison compares these strings byte for byte.
    fn profile_text(&mut self) -> String {
        let response = self.call(
            "tools/call",
            json!({"name": "get_profile", "arguments": {}}),
        );
        let result = response
            .get("result")
            .unwrap_or_else(|| panic!("no result: {response}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "get_profile errored: {response}"
        );
        result["content"][0]["text"]
            .as_str()
            .expect("tool text content")
            .to_string()
    }

    fn close(mut self) {
        drop(self.stdin);
        let status = self.child.wait().expect("wait");
        assert!(status.success(), "server exits cleanly on EOF");
    }
}

fn scratch_home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eigenstyle-apps-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    let home = scratch_home("proto");

    // Session A — the client declares the Apps extension.
    let mut a = Client::spawn(&home, ui_caps());
    let discovered = a.discover();
    let extensions = &discovered["capabilities"]["extensions"];
    assert_eq!(
        extensions["io.modelcontextprotocol/ui"]["mimeTypes"],
        json!([APP_MIME_TYPE]),
        "discover advertises the Apps extension: {discovered}"
    );
    assert!(
        discovered["capabilities"]["tools"].is_object(),
        "tools capability kept"
    );
    assert!(
        discovered["capabilities"]["resources"].is_object(),
        "resources capability advertised"
    );

    let frame = a.call("resources/list", json!({}));
    let resources = frame["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(resources.len(), 1, "exactly the profile-view resource");
    let resource = &resources[0];
    assert_eq!(resource["uri"], PROFILE_URI);
    assert_eq!(resource["mimeType"], APP_MIME_TYPE);
    assert_eq!(
        resource["_meta"]["ui"]["csp"]["connectDomains"],
        json!([]),
        "resource _meta.ui carries the no-external-origins CSP"
    );
    assert_eq!(resource["_meta"]["ui"]["csp"]["resourceDomains"], json!([]));
    assert_eq!(resource["_meta"]["ui"]["permissions"], json!({}));

    let frame = a.call("resources/read", json!({"uri": PROFILE_URI}));
    let contents = frame["result"]["contents"]
        .as_array()
        .expect("contents array");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["uri"], PROFILE_URI);
    assert_eq!(contents[0]["mimeType"], APP_MIME_TYPE);
    let html = contents[0]["text"].as_str().expect("html text");
    assert!(
        html.contains("Porter voice profile"),
        "the view renders the live profile markdown"
    );
    assert!(
        html.contains("\"sample_count\":6"),
        "the view renders the live corpus counts: payload present"
    );
    assert!(
        html.contains("id=\"profile-data\""),
        "payload block present"
    );

    let frame = a.call("tools/list", json!({}));
    let tools = frame["result"]["tools"].as_array().expect("tools array");
    let profile_tool = tools
        .iter()
        .find(|t| t["name"] == "get_profile")
        .expect("get_profile served");
    assert_eq!(
        profile_tool["_meta"]["ui"]["resourceUri"], PROFILE_URI,
        "the tool definition links its App resource"
    );

    let text_a = a.profile_text();
    let parsed: Value = serde_json::from_str(&text_a).expect("profile text is JSON");
    assert_eq!(
        parsed["fingerprint"]["features"].as_array().map(Vec::len),
        Some(45)
    );
    a.close();

    // Session B — the client withholds the extension entirely.
    let mut b = Client::spawn(&home, json!({}));
    b.discover();
    let text_b = b.profile_text();
    assert_eq!(
        text_a, text_b,
        "the get_profile text result is byte-identical with and without the extension"
    );
    b.close();
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let home = scratch_home("refusal");
    let mut client = Client::spawn(&home, json!({}));
    client.discover();
    let frame = client.call("resources/read", json!({"uri": "ui://eigenstyle/nope"}));
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "invalid params: {frame}");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or("")
            .contains("unknown resource: ui://eigenstyle/nope"),
        "message names the refused URI: {frame}"
    );
    client.close();
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn read_without_uri_is_refused_at_the_guard() {
    let home = scratch_home("guard");
    let mut client = Client::spawn(&home, json!({}));
    client.discover();
    let frame = client.call("resources/read", json!({}));
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "guard params error: {frame}");
    assert_eq!(error["message"], "resources/read requires a uri");
    client.close();
    let _ = std::fs::remove_dir_all(&home);
}
