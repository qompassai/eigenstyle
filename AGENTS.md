# AGENTS.md — eigenstyle

## What this repo is

Eigenstyle turns a measured writing fingerprint into a living system: "your voice profile as a tool". It is a Rust workspace (edition 2024, workspace version 1.0.4) with three front-ends over one core library — an MCP server, a terminal UI, and a GPUI desktop GUI — all fed by a corpus the owner keeps adding to. It is published on crates.io as `eigenstyle` and registered as `ai.qompass/eigenstyle` in `server.json`, with its agent card in `.well-known/agent-card.json`.

The fingerprint is measured, not vibes: sentence-length distribution, function-word profile, punctuation rates, parentheticals, hyphenated compounds, hedge/assertive balance, and first-person rate — the same features, tokenizer, rounding, and leave-one-out band calibration as the original Python reference from the voice skill. A parity test suite proves the Rust engine reproduces the Python numbers on the seed corpus.

## Layout and front-ends

Workspace members under `crates/`:

- `eigenstyle-core` — the shared library (pinned at 0.1.0 in its own manifest; that published version does not move with workspace releases)
- `eigenstyle` — the MCP server (stdio), binary `eigenstyle`
- `eigenstyle-tui` — the terminal UI (ratatui/crossterm), binary `eigenstyle-tui`
- `eigenstyle-gui` — the desktop GUI (GPUI, Wayland session), binary `eigenstyle-gui`

Run them with `cargo run --release -p <crate>`. All three share one store: `$EIGENSTYLE_HOME`, else `~/.local/share/eigenstyle/`. First open seeds the store from the skill's corpus (6 pieces, 7,674 words), fingerprint, and readable profile.

## MCP tools

- `check_draft` — score a draft: verdict CLOSE / DRIFTING / OFF-VOICE / UNRELIABLE, delta, top contributing features, avoid-list hits; with a source text/file it also accounts for every number and URL from the source.
- `get_exemplars` — verbatim exemplar paragraphs from included samples of one genre.
- `get_profile` — the readable profile and fingerprint summary, bands, and avoid list.
- `ingest_sample` — add writing (exactly one of text / file path / URL); title, genre, and authorship (`sole`/`blended`) are required and never silently defaulted. Ingesting never recomputes the fingerprint.
- `list_corpus` — the corpus manifest with metadata, word counts, and included flags.
- `recompute_fingerprint` — recompute from included samples and re-derive the bands; `dry_run: true` previews the deltas before anything is saved.

## Protocol and conventions

- MCP over stdio on rmcp 3.8, modern era only (protocol version 2026-07-28): sessions open with `server/discover`, requests carry their protocol version in `_meta`, and there is no `initialize` handshake. Legacy-era contact is refused at the front door with the typed `-32022` unsupported-version error. Fail-closed throughout: malformed frames, unknown tools, strict argument schemas, named size bounds.
- Attribution is a hard rule: never default or guess the authorship of an ingested sample.
- Fingerprint changes go through `recompute_fingerprint` semantics — preview with a dry run and review the band shifts before applying; do not hand-edit fingerprint data.
- Keep the Rust/Python parity property: changes to feature extraction, tokenizing, rounding, or band calibration must keep the parity suite green.
- Toolchain is pinned by `rust-toolchain.toml`. The Nix flake provides a pinned dev shell (fenix) and `nix flake check` is its gate; note the flake's own warning that the GUI package build is not yet sandbox-built, so Cargo on the host remains the build path until that blocker clears.
- Progress and compliance records live in `PROGRESS.md`, `CHANGELOG.md`, `COMPLIANCE.md`, and `UTILIZATION.md`; the phased roadmap is `.ai/roadmap.md`. Licence is Apache-2.0.
