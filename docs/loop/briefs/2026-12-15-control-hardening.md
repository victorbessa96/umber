# Kill brief — control-channel hardening (Wave A, kill W-A1)

Date: 2026-12-15. Author: Razul (dragon). Lock: `razul-control-hardening`
(already registered by the orchestrator — do NOT call kill-locks.sh).
Program: absorption brief `docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md`
items E2 + E3 (TextureCraft PRs #1011 "redact the control token in McpArgs
Debug output" and #1012 "log RPC errors instead of dropping them" are idea
evidence only — do not fetch them, do not copy code; clean-room).

## Mission

Two related, behavior-preserving hardening fixes in ONE file:
`crates/umber-app/src/control.rs`.

### E2 — redact the control token in Debug output

`BridgeControl` (control.rs:569-575) derives `Debug` while carrying
`pub token: String`. Any `{:?}` of it (or of a structure that formats it)
prints the live control token into logs and error output.

Fix: replace the derived Debug with a manual `impl Debug for BridgeControl`
that prints `port` and `token_file` (a path is not a secret) and a redacted
token marker (e.g. `token: "<redacted>"`). Keep `Clone`.

Audit (verify and note in the report, do not change what is already safe):
- `BridgeServer` (control.rs:556) — confirmed no Debug derive at authoring
  time; re-verify.
- `BridgeState` (control.rs:600) — derives `Default` only; it holds
  `Option<BridgeControl>`; confirm no Debug path formats it.
- Any other derive/format in control.rs or its callers that could reach the
  token value. Grep `{:?}` sites that format bridge/control structures.

### E3 — log RPC errors instead of dropping them

control.rs has ~36 `let _ =` sites (authoring-time census; re-census).
Examples: `write_json_line` drops at 232/246/252/281/292/309 (reply-write
failures — a closed client socket is a LEGITIMATE best-effort drop), thread
spawn drop at 205, `set_nodelay` at 266 (legitimate).

Audit EVERY `let _ =` site and classify each:
- (a) legitimate best-effort (client disconnect on write, socket options,
  spawn) — keep the drop; add a one-line comment where the classification
  is not obvious from context;
- (b) meaningful error loss (malformed request lines, auth failures, handler
  errors, protocol violations swallowed without a trace) — add a
  `tracing::warn!` or `tracing::debug!` log carrying the error and enough
  context (port, method id when known) to diagnose it. NEVER log the token
  value or full request payloads that may carry credentials.

control.rs currently has ZERO tracing usage; `tracing` is already a dependency
of umber-app (main.rs uses it). Add `use tracing::{debug, warn};` or use
fully-qualified paths — match the file's existing style.

HARD: no control-flow change, no wire-protocol change, no behavior change.
Logging + comments + the Debug redaction only. If an audit site turns out to
need a behavior change to log properly, note it in the report as owed and
leave the behavior untouched.

## Tests (in the existing `mod tests`, control.rs:828)

1. `bridge_control_debug_redacts_token` (RED first where feasible): build a
   `BridgeControl` with a sentinel token string, `format!("{:?}", ...)` must
   NOT contain the sentinel, and MUST contain the port and the token-file
   path when set.
2. For E3: follow the existing test idioms in `mod tests`. The repo has no
   established tracing-capture idiom in control.rs — do NOT invent one and
   do not add a test dependency. If a meaningful unit test is not reachable
   with existing patterns, say so in the report and rely on the classification
   table. That wall is expected-by-design, not a blocker.

## Hard constraints

- Edit ONLY `crates/umber-app/src/control.rs` (implementation + its tests
  module) and write the report file below. No other file.
- ZERO cargo: no fmt, clippy, test, build, or run commands. The dragon gates
  at consumption (WAVE MODE). Bash walls on lock scripts or cargo are
  expected-by-design; the lock is pre-registered, gates are dragon-side.
- No git commit/push/stash/checkout. No network. No new dependencies.
- No fabrication: every claim in the report must be checkable in the file;
  anything you could not verify goes in an explicit UNVERIFIED list.

## Report

Write `docs/loop/kill-reports/2026-12-15-control-hardening.md`:
- What changed (E2 shape, E3 sites classified).
- The E3 classification table: line anchor → class (a/b) → action taken.
- The E2 audit results (BridgeServer, BridgeState, other `{:?}` reaches).
- UNVERIFIED list (everything you could not run, per zero-cargo).
- Any owed behavior change you deliberately left untouched.

## Definition of done

- Manual Debug impl redacts the token; Clone preserved; port/token_file shown.
- Every `let _ =` site in control.rs classified (a/b) in the report table.
- Meaningful-loss sites log with tracing; no token values or credential-
  bearing payloads in any log line.
- Redaction test added; report written; nothing else touched.