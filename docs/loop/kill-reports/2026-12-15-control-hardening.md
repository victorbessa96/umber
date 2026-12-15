# Kill report — control-channel hardening (Wave A, W-A1)

Date: 2026-12-15. File touched: `crates/umber-app/src/control.rs` only
(implementation, module docs, tests). Lock: `razul-control-hardening`.

## What changed

### E2 — `BridgeControl` Debug redaction

`crates/umber-app/src/control.rs:624-640`: replaced `#[derive(Debug, Clone)]`
with `#[derive(Clone)]` plus a manual `impl std::fmt::Debug for BridgeControl`
that prints:

- `port` (unchanged value),
- `token_file` (path is not a secret),
- `token: "<redacted>"` (never the live token).

`Clone` is preserved. A module-doc paragraph (lines 24-28) records the
logging/redaction rule.

### E3 — `let _ =` audit and logging

Re-census of `crates/umber-app/src/control.rs`: **36** `let _ =` sites
(27 production, 9 test-only; count unchanged from the authoring-time census).
All 36 are classified in the table below.

**Logging backend note (brief discrepancy):** the brief states `tracing` is a
dependency of `umber-app` and `main.rs` uses it. In the current tree neither
is true: `Cargo.toml` and the workspace have no `tracing` entry, and
`crates/umber-app/src/main.rs` / other app modules use `log::warn!` /
`log::info!` / `log::error!` with `env_logger` (and `crates/umber-app/Cargo.toml`
lists `log = { workspace = true }`). Adding `tracing` would require a new
dependency and editing `Cargo.toml`, both forbidden by this brief. The logs
therefore use fully-qualified `log::warn!` / `log::debug!`, matching the
existing app idiom.

Log lines carry the listening port and (when known) the method id / command
id; the auth-failure path distinguishes token mismatch from a non-`auth` first
method and debug-escapes the method string (`{method:?}`). No log line prints
the token, the supplied token, a raw request line, or any request payload.

## E3 classification table (final line anchors in `control.rs`)

> Anchor-drift note (dragon, post-battery): the E0382 clone fix in the
> `command.run` arm landed after the claw finished, shifting anchors below
> it by +1..+3 (report 468 is now 471; 922 is now 923; etc.). Classes and
> actions are unaffected; anchors are as of claw completion.

| Line anchor | Site | Class | Action taken |
|---|---|---|---|
| 212 | control accept-loop connection `spawn` drop | (a) | Kept drop; added best-effort spawn comment. |
| 242 | `auth_first` malformed-JSON error reply write | (b) | Added `log::warn!` (port, malformed auth json, no payload) at 240; reply write kept best-effort with comment. |
| 264 | `auth_first` `unauthorized` error reply write | (b) | Added `log::warn!` (port; token mismatch vs non-`auth` first method, debug-escaped method) at 256-262; reply write kept best-effort with comment. |
| 271 | `auth_first` auth-ok reply write | (a) | Kept drop; added best-effort comment. |
| 286 | `handle_conn` `set_nodelay` | (a) | Kept drop; added socket-option comment. |
| 306 | `LineRead::TooLong` error reply write | (b) | Added `log::warn!` (port, byte limit) at 301-304; reply write kept best-effort with comment. |
| 319 | loop malformed-JSON error reply write | (b) | Added `log::warn!` (port, malformed request line, no line contents) at 317; reply write kept best-effort with comment. |
| 338 | `ui.inspect` handler error reply write | (b) | Added `log::warn!` (port, method id `ui.inspect`, error `e`) at 336; reply write kept best-effort with comment. |
| 354 | `viewport.screenshot` handler error reply write | (b) | Added `log::warn!` (port, method id, `e`) at 352; reply write kept best-effort with comment. |
| 370 | `job.status` handler error reply write | (b) | Added `log::warn!` (port, method id, `e`) at 368; reply write kept best-effort with comment. |
| 386 | `command.list` handler error reply write | (b) | Added `log::warn!` (port, method id, `e`) at 384; reply write kept best-effort with comment. |
| 402 | `mesh.load` / `project.open` missing `params.path` error reply write | (b) | Added `log::debug!` (port, matched method id, missing path; no payload) at 400; reply write kept best-effort with comment. |
| 420 | `mesh.load` / `project.open` forward-to-UI error reply write | (b) | Added `log::warn!` (port, matched method id, `e`) at 418; reply write kept best-effort with comment. |
| 433 | `assets.gc` handler error reply write | (b) | Added `log::warn!` (port, method id `assets.gc`, `e`) at 431; reply write kept best-effort with comment. |
| 450 | `command.run` dialog-command refusal reply write | (b) | Added `log::debug!` (port, refused catalog command id) at 446-448; reply write kept best-effort with comment. |
| 468 | `command.run` forward-to-UI error reply write | (b) | Added `log::warn!` (port, `command.run`, debug-escaped command id, `e`) at 464-466; reply write kept best-effort with comment. |
| 481 | `command.run` missing `params.id` error reply write | (b) | Added `log::debug!` (port, `command.run`, missing id) at 477-479; reply write kept best-effort with comment. |
| 492 | unknown method error reply write | (b) | Added `log::warn!` (port, debug-escaped unknown method) at 490; reply write kept best-effort with comment. |
| 500 | success result reply write | (a) | Kept drop; added best-effort comment. |
| 691 | bridge accept-loop connection `spawn` drop | (a) | Kept drop; added best-effort spawn comment. |
| 756 | `bridge_cleanup` `child.kill()` | (a) | Kept drop; added best-effort kill comment (the following `wait()` still reaps). |
| 766 | `bridge_cleanup` `out.shutdown(Both)` | (a) | Kept drop; added best-effort shutdown comment. |
| 785 | `bridge_conn` `set_nodelay` | (a) | Kept drop; added socket-option comment. |
| 801 | bridge-busy error reply write | (b) | Added `log::debug!` (bridge port, busy rejection) at 799; reply write kept best-effort with comment. |
| 814 | bridge child-spawn-failed error reply write | (b) | Added `log::warn!` (bridge port, spawn error `e`) at 812; reply write kept best-effort with comment. |
| 830 | `bridge_conn` early no-pipes path `child.kill()` | (a) | Kept drop; added best-effort kill/wait comment. |
| 831 | `bridge_conn` early no-pipes path `child.wait()` | (a) | Kept drop; same comment as 830. |
| 922 | test `roundtrip` helper `let _ = token;` | (a) | Test-only unused-parameter discard; unchanged. |
| 1028 | test drain `reply.send` (`Inspect`) | (a) | Test-only mock UI drain; unchanged. |
| 1031 | test drain `reply.send` (`Screenshot`) | (a) | Test-only mock UI drain; unchanged. |
| 1036 | test drain `reply.send` (`ListCommands`) | (a) | Test-only mock UI drain; unchanged. |
| 1039 | test drain `reply.send` (`RunCommand`) | (a) | Test-only mock UI drain; unchanged. |
| 1042 | test drain `reply.send` (`LoadMesh`) | (a) | Test-only mock UI drain; unchanged. |
| 1045 | test drain `reply.send` (`OpenProject`) | (a) | Test-only mock UI drain; unchanged. |
| 1048 | test drain `reply.send` (`JobStatus`) | (a) | Test-only mock UI drain; unchanged. |
| 1101 | test `assets_gc...` cleanup `remove_dir_all` | (a) | Test-only pre-cleanup; unchanged. |

Class key: **(a)** legitimate best-effort drop (socket option, spawn, reply
write on a possibly-closed peer, process cleanup, test helper); **(b)**
meaningful error/protocol/auth/handler loss now logged.

No control flow, wire-protocol shape, or reply content changed — logging,
comments, and the `Debug` redaction only.

## E2 audit results

- **`BridgeServer`** (`control.rs:612`, previously 556): no `Debug` derive or
  impl; re-verified. It still exposes `pub token: String`, but cannot be
  formatted with `{:?}`.
- **`BridgeState`** (`control.rs:666-667`): derives `Default` only; holds
  `Option<BridgeControl>` and has no `Debug` impl. No `{:?}` path in
  `control.rs` formats it.
- **`ControlServer`** (`control.rs:152`): no `Debug` derive/impl.
- **`ControlRequest`** (`control.rs:89`): no `Debug` derive/impl.
- **Other derives/format reaches:** a `{:?}` grep over `control.rs` found no
  bare `{:?}` / `{:#?}` formatting of control/bridge structures before this
  kill; the only new `:?` uses are debug-escaped non-secret log fields
  (`method`, `cmd_id`, unknown method) and the new redaction test's intentional
  `format!("{with_file:?}")`. Callers were audited: only
  `crates/umber-app/src/main.rs` references `ControlServer` / `BridgeServer` /
  `BridgeControl` (construction at ~7349, storage in `UmberApp` at ~2551-2554,
  `start_bridge` call at ~7371). `UmberApp` has no `Debug` derive; its
  `eprintln!` startup messages print only the port and token-file path (or
  `UMBER_CONTROL_TOKEN` env-var name), never the token value. Test cases
  construct `BridgeControl` but never format it with `{:?}` outside the new
  redaction test.

## Tests added

- `crates/umber-app/src/control.rs:1306` —
  `bridge_control_debug_redacts_token`: builds `BridgeControl` with a sentinel
  token, asserts `format!("{:?}")` does not contain the sentinel and contains
  port, token-file path when set, and `<redacted>`; also covers the
  `token_file: None` (env-token) shape.
- E3: no log-capture test added. `control.rs` has no existing
  tracing/log-capture idiom and the brief forbids inventing one or adding a
  test dependency; the classification table above is the verification record.
  The existing wire-level tests continue to exercise the unchanged behavior.

## Judgment calls

- Used `log::warn!` / `log::debug!` instead of `tracing::*` because no
  `tracing` dependency exists in the workspace (see discrepancy note above);
  `log` is already an `umber-app` dependency and the repo-wide idiom.
- Severity split: `warn!` for auth rejections, malformed/oversized request
  lines, handler/forward errors, unknown methods, and bridge child-spawn
  failure; `debug!` for expected client-input failures (missing
  `params.path`/`params.id`), dialog-command refusal, and bridge-busy
  rejection.
- Port context in `auth_first` and `bridge_conn` is derived from
  `writer.local_addr()` / `stream.local_addr()` with `unwrap_or(0)` fallback,
  avoiding signature changes; the fallback affects log context only.
- Client-supplied strings in logs (non-`auth` method, unknown method,
  `command.run` id) use `{:?}` escaping rather than raw interpolation; the
  supplied auth token and raw request lines/payloads are never logged.
- Left the 9 test-only `let _ =` sites unchanged; they are test helpers, not
  runtime error loss.

## UNVERIFIED (zero-cargo kill)

- No `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test`, `cargo check`, or `cargo build`/run was executed.
- Compilation of the manual `Debug` impl, `log::warn!`/`log::debug!` macro
  calls (including captured format args like `{method:?}`), and the new test
  is therefore not compiler-verified here.
- `scripts/verify-kill.sh` was not run (it invokes formatting/rewrites and is
  outside the zero-cargo wall); brace/paren balance was spot-checked manually
  only.
- Runtime log emission (that `env_logger` displays the new lines and that
  debug-level lines appear only when enabled) was not observed.
- `bridge_control_debug_redacts_token` was not executed.
- No files outside `control.rs` and this report were modified.

## Owed / deliberately untouched

- No log-related behavior change was required to log any `let _ =` site; all
  fixes are logging/comments/redaction only.
- Non-`let _ =` silent error paths remain untouched (out of the brief's
  census): e.g. `stream.try_clone()` `Err(_) => return` in `handle_conn` and
  `bridge_conn`, `read_bounded_line` `Err(_)` returns/breaks, listener
  `incoming()` `Err(_) => continue`, and the `bridge_conn` early no-pipes path
  returning without replying. If the dragon wants those logged too, it is a
  follow-up (logging-only; no protocol change).
- E3 has no automated log-capture test by design (see Tests added); a future
  kill could add a small ring-buffer `log` recorder test if desired.
