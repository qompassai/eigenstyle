# Capability doc — eigenstyle

- **Server:** eigenstyle 1.0.4 (`ai.qompass/eigenstyle`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/eigenstyle/bin/eigenstyle` (live probe 2026-12-11; gunsmith specs at `/opt/eigenstyle/specs/`, generated from source commit `84570ea`)
  - This repo's source at `main` (`d102d2d`, which merges the Apps lineage the installed build was generated from — the installed surface is reproducible from `main`)
- **Probe basis:** LIVE — `server/discover`, `tools/list`, `prompts/list`, `resources/list`, and `resources/templates/list` against the installed binary; list/discover calls only, no tool calls were made
- **Evidence rule:** every claim below traces to that live probe or to source in this tree — file named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — eigenstyle

    - **Server:** eigenstyle 1.0.4 (`ai.qompass/eigenstyle`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/eigenstyle/bin/eigenstyle` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Verify voice with eigenstyle before presenting text as the owner's: get_profile and get_exemplars first when drafting in that voice, then check_draft on the finished draft — never claim the voice from memory alone.\n…\nNever invent a genre, an authorship, or a fingerprint value the tools did not return."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as eigenstyle enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns exactly one resource and `read_resource` renders it from live state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it should carry):
    ```markdown
    | get_profile | unset → F | unset → T | unset → F | unset → T | T | F | T | F | Effective fingerprint, bands, avoid list; pure read. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "draft-in-voice" },
          "argument": { "name": "genre", "value": "res" } } }

    ← { "result": { "completion": {
          "values": ["research-letter", "research-preprint"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as this doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601` for `prompts/list` and `resources/templates/list`, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration — the verify verdict):
    ```json
    "outputSchema": { "type": "object", "properties": { "verdict": { "type": "string" }, "delta": { "type": ["number", "null"] }, "words": { "type": "integer" } }, "required": ["verdict", "words"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No annotations on any of the 6 tools.**
      - Spec defaults present even `get_profile`, a pure read, as a destructive open-world write.
      - Fix: set the §3 profiles in `tool_definitions()`. Declaration only, no behaviour change.
    ```

---

## 1. Instructions

- **Current state: present, but one line.**
  - A live `server/discover` against the installed server returns an `instructions` string of 433 chars on a single line — so its first line is 433 chars, over the 250-char window some clients show, and the Apps note crowds out the operating rules.
  - The current string covers exactly two rules (ingest never recomputes; recompute is explicit, dry-run first) and the Apps view; it carries no call/skip pairing for the drafting workflow, no authorship rule, and no failure behaviour.
  - In source it is the `INSTRUCTIONS` const in `crates/eigenstyle/src/server.rs`, set in `get_info`.
- **Counts (recommended replacement):** 2,022 chars total; first line 214 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (DRAFT ONLY — not landed):

```json
"instructions": "Verify voice with eigenstyle before presenting text as the owner's: get_profile and get_exemplars first when drafting in that voice, then check_draft on the finished draft — never claim the voice from memory alone.\nEigenstyle is the Qompass AI voice-profile server: a corpus of the owner's writing samples, a measured stylometric fingerprint over that corpus, verbatim exemplars by genre, and a deterministic draft checker (no model calls). The fingerprint never changes silently.\nWhen drafting in the owner's voice, call get_profile for the effective fingerprint, bands and avoid list, and get_exemplars with the draft's genre before writing; call list_corpus when you need to know what the corpus actually holds. If the task is not writing in, checking, or curating this voice, do not call eigenstyle at all.\nScore every finished draft with check_draft: supply exactly one of text / file_path, and pass source_text or source_file_path when the draft rewrites a source, so dropped numbers and broken URLs are accounted for. Read the verdict as returned — CLOSE, DRIFTING, OFF-VOICE, or UNRELIABLE (a draft under the word floor cannot be judged) — and surface avoid-list hits and integrity findings instead of smoothing them over.\nAdd writing only through ingest_sample: title, genre and authorship (sole or blended) are required and attribution is never defaulted; supply exactly one of text / file_path / url. Ingesting never recomputes the fingerprint.\nRecompute only through recompute_fingerprint, always with dry_run=true first: review the feature deltas and band shifts, and apply (dry_run=false) only after that preview. User corrections overlay computed values in the effective fingerprint get_profile returns.\nRead failures by name and stop: argument failures return -32602, domain failures return isError text carrying a stable error code — a refusal or an UNRELIABLE verdict is the gate working, not an error to route around. Never invent a genre, an authorship, or a fingerprint value the tools did not return."
```

- **Drafting notes** — every rule in the draft traces to the live surface or the handlers in `crates/eigenstyle/src/server.rs`:
  - The exactly-one-of rules are the handlers' own: `read_text_source` (check_draft) and `read_sample_text` (ingest_sample) refuse any other combination as a params error.
  - The authorship rule is the tool description's own ("attribution is never defaulted"); `title`, `genre`, and `authorship` are the schema's required fields.
  - The failure split is the dispatch's own taxonomy (server.rs header): params failures return protocol error `-32602`; domain failures return `isError` content carrying the core error's stable code.
  - UNRELIABLE is the checker's word-floor verdict (`crates/eigenstyle-core/src/checker.rs`, `Verdict::Unreliable`): stylometry cannot judge a draft below the floor, so the draft presents it as a gate result, not an error.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is honest — every declaration is backed live (§2 fields below).
  - The capability-class gaps are elsewhere: the missing annotations (§3), the one-line `instructions` (§1), and two list methods that answer `-32601` instead of empty lists (§4, §6).

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both answer `-32601` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — eigenstyle enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (eigenstyle enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in code: `crates/eigenstyle/src/app.rs` serves the voice-profile view as the `ui://eigenstyle/voice-profile` resource, rendered at read time from a fresh `get_profile` + `list_corpus` snapshot (`read_resource` in `server.rs`).
  - `get_profile`'s tool definition carries the `_meta.ui.resourceUri` link — verified live in `tools/list`.
  - Verified live: the resource is in `resources/list` with an empty-domain CSP and no permissions requested.
  - Degradation is structural: the text profile from `get_profile` is complete without the extension.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; nothing in source implements a logging surface.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (eigenstyle enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts; its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
  - Defect noted, not a declaration gap: a live `prompts/list` answers `-32601` (method not found) instead of an empty list — see §6 gap 4.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (eigenstyle enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: `list_resources` returns exactly one resource (the Apps profile view) and `read_resource` renders it from live store state; any other URI is a typed refusal (`invalid_params`, "unknown resource").
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 6 tools served from compiled-in definitions (`tool_definitions()` in `crates/eigenstyle/src/server.rs`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **6 tools**, and **none carries any annotation at all**.
  - In source, `tool_definitions()` builds each tool with `Tool::new(name, description, schema)` and sets only `get_profile`'s `_meta.ui` link; no annotations are set anywhere.
  - So every hint below is currently "unset → spec default", and the defaults invert reality for the reads: a pure read presents as a destructive, open-world write.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (check_draft, get_exemplars, get_profile, list_corpus):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the ingest profile** (additive write that can fetch a URL):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": true }
```

- **What you enter — the recompute profile** (overwrites the stored fingerprint on the apply path):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### All six tools — current (all unset) vs recommended

| Tool | readOnly cur → rec | destructive cur → rec | idempotent cur → rec | openWorld cur → rec | Justification (from the handlers in `server.rs`) |
|---|---|---|---|---|---|
| check_draft | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Deterministic scoring against the stored fingerprint (`check_draft` in eigenstyle-core); reads the draft (inline or a caller-named local file) and changes nothing. Same arguments, same report. |
| get_exemplars | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Verbatim paragraphs from included corpus samples of one genre; pure read over server-held state. |
| get_profile | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Effective fingerprint (corrections applied), bands, avoid list, corpus counts; pure read. Also carries the `_meta.ui` link — not an annotation concern. |
| ingest_sample | unset → F → **F** | unset → T → **F** | unset → F → **F** | unset → T → **T** | Additive only: appends one sample and saves the corpus; never touches the fingerprint (`fingerprint_recomputed: false` in its own result). Not idempotent — a retry adds a second sample. openWorld stays T, and here the default is accidentally right: the `url` source fetches an arbitrary URL (`fetch_url_text`). |
| list_corpus | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Manifest view of the corpus with totals; pure read. |
| recompute_fingerprint | unset → F → **F** | unset → T → **T** | unset → F → **T** | unset → T → **F** | On the apply path (`dry_run=false`) it replaces the stored fingerprint and bands (`store.recompute` → `save_fingerprint`) — overwriting stored data, the spec's destructive case; user corrections are carried over, not lost. Idempotent T: recomputing the same corpus converges to the same fingerprint, so a repeat has no additional effect. The `dry_run=true` path saves nothing, but annotations are per-tool, so the apply path governs. |

- **The structural point:** with no annotations set, a client applying the spec's defaults cannot distinguish `get_profile` (a pure read) from `recompute_fingerprint` (a fingerprint overwrite) or `ingest_sample` (a corpus write that can fetch the open web) — all six present identically as destructive open-world writes.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601` (method not found) for both `prompts/list` and `resources/templates/list`.
  - The single resource is a fixed URI (`ui://eigenstyle/voice-profile`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-miss worth recording:**
  - `get_exemplars`' `genre` argument is chosen from a server-held set (the genres present in the corpus, visible via `list_corpus`), which *looks* like a completions candidate.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If eigenstyle ever grows prompts (e.g. a "draft-in-voice" prompt taking a genre argument), that argument becomes the first real candidate, completing from the corpus's genre set.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — eigenstyle serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "draft-in-voice" },
      "argument": { "name": "genre", "value": "res" } } }

← { "result": { "completion": {
      "values": ["research-letter", "research-preprint"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - **No tool returns `structuredContent`, and none declares an `outputSchema`** (live `tools/list`; source below).
  - In source, `call_tool` (`crates/eigenstyle/src/server.rs`) wraps every success as a single text block holding the pretty-printed JSON payload — the payload is already a stable structured `Value` at that point, and the wrapper flattens it to text at the last step.
  - Failures stay `isError` results carrying `{"error": {"code", "message"}}` as text — by design, and correctly so (below).
- **Recommendation:** return the payload as `structuredContent` alongside the text, and declare `outputSchema` per tool — clients (above all, callers consuming the verify verdict programmatically) currently have to re-parse pretty-printed text to get data the server already holds as a value.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — check_draft** (the verify verdict; the surface's reason to exist)
  - Shape from `CheckReport` in `crates/eigenstyle-core/src/checker.rs` — field set is the struct's own; the `verdict` enum spelling to be pinned from the serialized payload at implementation time.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "words": { "type": "integer" }, "delta": { "type": ["number", "null"] }, "verdict": { "type": "string", "enum": ["close", "drifting", "off-voice", "unreliable"] }, "close_max": { "type": "number" }, "drifting_max": { "type": "number" }, "top_features": { "type": "array", "items": { "type": "object", "properties": { "feature": { "type": "string" }, "draft": { "type": "number" }, "reference_mean": { "type": "number" }, "z": { "type": "number" } } } }, "integrity": { "type": "object", "properties": { "dropped_numbers": { "type": "array", "items": { "type": "string" } }, "dropped_urls": { "type": "array", "items": { "type": "string" } }, "malformed_urls": { "type": "array", "items": { "type": "string" } } } }, "avoid_hits": { "type": "array", "items": { "type": "object", "properties": { "phrase": { "type": "string" }, "count": { "type": "integer" } } } } }, "required": ["words", "verdict", "top_features", "integrity", "avoid_hits"] }
```

- **Candidate 2 — get_profile** (the fingerprint every drafting caller consumes first)
  - Shape from `tool_get_profile`'s payload construction in `server.rs`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "profile_markdown": { "type": "string" }, "fingerprint": { "type": "object", "properties": { "features": { "type": "array", "items": { "type": "object", "properties": { "name": { "type": "string" }, "mean": { "type": "number" }, "sd": { "type": "number" }, "user_corrected": { "type": "boolean" } } } }, "bands": { "type": "object", "properties": { "close_max": { "type": "number" }, "drifting_max": { "type": "number" } } }, "calibration_method": { "type": "string" }, "corpus_pieces": {} } }, "avoid_list": { "type": "array" }, "corpus": { "type": "object", "properties": { "samples": { "type": "integer" }, "included_words": { "type": "integer" } } } }, "required": ["profile_markdown", "fingerprint", "avoid_list"] }
```

- **Candidate 3 — recompute_fingerprint** (the receipt is the delta record a reviewer approves against)
  - Shape from `tool_recompute_fingerprint`'s payload construction in `server.rs`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "dry_run": { "type": "boolean" }, "saved": { "type": "boolean" }, "piece_count": { "type": "integer" }, "bands_before": { "type": "object" }, "bands_after": { "type": "object" }, "changed_features": { "type": "array", "items": { "type": "object", "properties": { "feature": { "type": "string" }, "old_mean": { "type": "number" }, "new_mean": { "type": "number" }, "old_sd": { "type": "number" }, "new_sd": { "type": "number" } } } }, "loo_deltas": { "type": "array" } }, "required": ["dry_run", "saved", "changed_features"] }
```

- **Candidate 4 — ingest_sample** (the receipt carries the fingerprint-unchanged guarantee)
  - Shape from `tool_ingest_sample`'s payload construction in `server.rs`; the `sample` row is `manifest_row`'s shape.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "sample": { "type": "object", "properties": { "id": {}, "title": { "type": "string" }, "genre": { "type": "string" }, "authorship": { "enum": ["sole", "blended"] }, "source": { "type": "string" }, "words": { "type": "integer" }, "included": { "type": "boolean" } } }, "corpus_included_words": { "type": "integer" }, "fingerprint_recomputed": { "const": false }, "note": { "type": "string" } }, "required": ["sample", "fingerprint_recomputed"] }
```

- **Candidate 5 — list_corpus / get_exemplars** (the remaining reads)
  - Follow the same pattern at lower urgency — `list_corpus`' manifest rows are `manifest_row`'s shape (candidate 4's `sample`), and `get_exemplars` returns `{genre, count, exemplars}`; declare once the shapes are pinned.
- **What stays text: error results, deliberately.**
  - A domain failure is a sentence with a stable code (the core error's `code()`), carried in the `isError` text.
  - Forcing it into a schema would spend the schema budget where no client needs machine shape.
  - The `isError` flag already carries the machine-readable part.
  - Note the one text field inside a structured candidate: `get_profile`'s `profile_markdown` is prose by nature — it stays a string field *within* the structured payload, not a reason to keep the whole result text-only.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No annotations on any of the 6 tools.**
  - Spec defaults (readOnly F, destructive T, idempotent F, openWorld T) present even `get_profile`, `list_corpus`, and `check_draft` — pure reads — as destructive open-world writes, indistinguishable from `ingest_sample` (a corpus write that can fetch an arbitrary URL) and `recompute_fingerprint` (a fingerprint overwrite).
  - A client that auto-approves read-only tools, or warns on destructive ones, gets exactly the wrong signal on every tool this server has.
  - Fix: set the three profiles in §3 in `tool_definitions()` (`crates/eigenstyle/src/server.rs`). Declaration only, no behaviour change.
- **2. `instructions` is a single 433-char line whose rules sit outside the first-250 window.**
  - The drafting workflow (profile + exemplars before writing, check_draft after), the never-defaulted authorship rule, and the failure behaviour are nowhere in it; what is in it past char 250 is invisible to clients that show only the first line's window.
  - Fix: replace the `INSTRUCTIONS` const with the §1 draft (2,022 chars total, first line 214). One string, no surface change.
- **3. `outputSchema` declared on 0 of 6 tools and `structuredContent` returned by none, while every success payload is already a stable structured `Value`.**
  - The verify verdict — the payload a caller most needs as data — reaches clients only as pretty-printed text to re-parse.
  - Fix: have `call_tool` attach the payload as `structuredContent` alongside the text, and declare the §5 schemas, check_draft and get_profile first. Pure declaration/emission work against existing payloads.
- **4. `prompts/list` and `resources/templates/list` answer `-32601` instead of empty lists.**
  - The capabilities are honestly undeclared, but a client that lists anyway meets a method-not-found error rather than the era's normal empty result — the same defect class recorded on several fleet siblings.
  - Fix: serve empty lists for both methods. No declaration change follows (§2, §4 stand).
- **Everything else probed needs no work:**
  - The capability declarations, including the Apps extension (backed live: resource, `_meta.ui` link, empty-domain CSP)
  - The absence of completions and prompts
  - The installed surface's reproducibility from `main` (no divergence: `main` merges the Apps lineage the installed 1.0.4 was generated from)
