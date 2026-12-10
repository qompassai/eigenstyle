//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the voice fingerprint profile view. The
//! server advertises the Apps extension in its capabilities,
//! declares the view as an ordinary `ui://` resource carrying
//! the Apps MIME type, and links it from `get_profile` via the
//! tool's `_meta.ui.resourceUri`. The HTML is a single
//! self-contained file (no external origins — the resource's
//! `_meta.ui.csp` allows none) rendered at read time from a
//! fresh `get_profile` + `list_corpus` snapshot; when a host's
//! bridge answers, the page can refresh itself by calling
//! `get_profile` through the host.
//!
//! Graceful degradation is structural, not a fallback path:
//! `get_profile` keeps returning the complete profile as its
//! ordinary text result whether or not the client declared the
//! extension. The App is an enhancement for hosts that render
//! it, never the only path to the data.

use rmcp::model::{MetaObject, Resource};
use serde_json::{Map, Value, json};

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const PROFILE_URI: &str = "ui://eigenstyle/voice-profile";

/// The Apps profile MIME type the view is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the view: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": PROFILE_URI}));
    meta
}

/// The profile view as a listable resource.
pub fn profile_resource() -> Resource {
    let mut resource = Resource::new(PROFILE_URI, "voice-profile");
    resource.title = Some("Voice fingerprint profile".to_string());
    resource.description = Some(
        "Eigenstyle's measured voice fingerprint rendered as an MCP App: the \
         readable profile, feature means and spreads with user-corrected flags, \
         verdict bands, the avoid list, and corpus counts. The same profile is \
         available as ordinary text from the get_profile tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Render the profile view HTML from a live snapshot: the
/// `get_profile` payload plus the `list_corpus` payload, both
/// taken at read time (see `server.rs::read_resource` — the
/// bound is that a resource read only reads the in-memory
/// store; it never ingests, recomputes, or fetches).
pub fn render_profile(payload: &Value) -> String {
    embed_payload(payload)
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so a corpus
/// title or profile string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__PROFILE_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Eigenstyle — voice fingerprint</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .corrected { color: #9a6a00; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
  pre { white-space: pre-wrap; font-size: .82rem; background: #f6f6f6; padding: .6rem; border-radius: .4rem; }
  .avoid li { margin-bottom: .25rem; font-size: .85rem; }
</style>
</head>
<body>
<h1>Voice fingerprint</h1>
<div class="sub" id="sub">Loading profile…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Feature</th><th>Mean</th><th>SD</th><th>Corrected</th></tr></thead>
  <tbody id="features"></tbody>
</table>
<h2>Avoid list</h2>
<div id="avoid"></div>
<h2>Profile</h2>
<pre id="markdown"></pre>
<script type="application/json" id="profile-data">__PROFILE_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function chip(text) {
  var span = document.createElement("span");
  span.className = "chip";
  span.textContent = text;
  return span;
}
function render(payload) {
  var profile = payload.profile || {};
  var fp = profile.fingerprint || {};
  var bands = fp.bands || {};
  var corpus = payload.corpus || {};
  document.getElementById("sub").textContent =
    "calibration " + (fp.calibration_method || "?") +
    " · close ≤ " + bands.close_max + " · drifting ≤ " + bands.drifting_max;
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  chips.appendChild(chip("samples: " + (corpus.sample_count == null ? "?" : corpus.sample_count)));
  chips.appendChild(chip("included words: " + (corpus.included_words == null ? "?" : corpus.included_words)));
  chips.appendChild(chip("total words: " + (corpus.total_words == null ? "?" : corpus.total_words)));
  chips.appendChild(chip("features: " + ((fp.features || []).length)));
  var tbody = document.getElementById("features");
  tbody.innerHTML = "";
  (fp.features || []).forEach(function (f) {
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(f.name) + "</td>" +
      "<td>" + esc(f.mean) + "</td>" +
      "<td>" + esc(f.sd) + "</td>" +
      '<td class="corrected">' + (f.user_corrected ? "user-corrected" : "") + "</td>";
    tbody.appendChild(tr);
  });
  var avoid = document.getElementById("avoid");
  var entries = profile.avoid_list || [];
  if (!entries.length) {
    avoid.innerHTML = "";
  } else {
    var ul = document.createElement("ul");
    ul.className = "avoid";
    entries.forEach(function (e) {
      var li = document.createElement("li");
      li.textContent = typeof e === "string" ? e : JSON.stringify(e);
      ul.appendChild(li);
    });
    avoid.innerHTML = "";
    avoid.appendChild(ul);
  }
  document.getElementById("markdown").textContent = profile.profile_markdown || "";
}
var initial = JSON.parse(document.getElementById("profile-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call get_profile and push the fresh result back
// as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            render({profile: JSON.parse(content[i].text), corpus: initial.corpus});
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "eigenstyle-voice-profile", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "get_profile", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          render({profile: JSON.parse(content[i].text), corpus: initial.corpus});
        } catch (e) { /* keep the embedded snapshot */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"x": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        // The only literal closing script tags are the template's own two.
        assert_eq!(page.matches("</script>").count(), 2);
        assert!(page.contains("\\u003c/script>"));
    }

    #[test]
    fn profile_resource_carries_the_apps_shape() {
        let resource = profile_resource();
        assert_eq!(resource.uri, PROFILE_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }

    #[test]
    fn render_embeds_the_live_payload() {
        let payload = json!({"profile": {"profile_markdown": "Porter voice profile"},
                              "corpus": {"sample_count": 6}});
        let page = render_profile(&payload);
        assert!(page.contains("Porter voice profile"));
        assert!(page.contains("id=\"profile-data\""));
    }
}
