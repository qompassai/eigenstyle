# CLAUDE.md — eigenstyle

`AGENTS.md` in this repository is the primary instruction file. Read it first and follow it; this file only adds Claude Code notes.

## Claude Code notes

- Read `.ai/roadmap.md` before starting roadmap work: it uses the bloch task flow (`bloch task start R-xxx` before working a task, `bloch task done R-xxx` when complete — done runs the task's verify commands and flips it green only if all pass, with no override; `bloch task fail R-xxx` records a failure). Lessons land in `.ai/memory/lessons.md` via the inbox/promote flow described there.
- Build and test with Cargo using the pinned toolchain (`rust-toolchain.toml`); the roadmap's baseline gates are `cargo build` and `cargo test` from a clean checkout.
- Do not "fix" the workspace version split: `eigenstyle-core` stays at its own published 0.1.0 while the workspace line is 1.0.4 — the split is deliberate and documented in the workspace `Cargo.toml`.
- The GUI crate needs a Wayland session to run; the TUI and the stdio MCP server are the headless-checkable front-ends.
- When drafting or checking text against the profile, prefer calling the server's own tools (`check_draft`, `get_exemplars`, `get_profile`) over re-implementing the fingerprint logic in the session.
