# Wave A review — W-A1 control hardening + W-A3 status-bar readout (deepseek seat, combined, round 1)

Provenance: opencode `deepseek-v4.1-flash-free` (the operator-pinned default
lane, 2026-12-15; the pi/NIM review lane was saturated with repeated 503
queue limits), read-only adversarial review dispatched by Razul (dragon).
Author seat: SAME family (deepseek) — the different-family requirement is
NOT met by lane saturation; compensated by the mandated source-verified
evidence rule (every file:line checked against the repo), the dragon's
artifact-side consumption of both diffs, and the green battery.

Verdicts: W-A1: SHIP. W-A3: SHIP (final lines of body, verbatim below,
unsanitized).

Dragon disposition at landing: W-A1 log-amplification MINOR FIXED
pre-landing (`log_clip` 64-char cap on the three unbounded client-string
sites); anchor-drift note added to the kill report; the `{method}` Display
NIT left as-is (literal match arms, not exploitable — recorded). W-A3
gating-test gap FIXED pre-landing (tile=None + paint_bytes=Some(0)
assertion now pins the paint_bytes keying); report formatting NIT and the
stale-comment NIT recorded as follow-ups. Battery green at final state.

---

I'll start by reading the actual diffs and source files — every claim gets checked against the repo.
## KILL W-A1 — control-channel hardening

1. **Discrepancy claim (tracing vs log) — no defect (verified).** `Cargo.toml:68-69` has only `log = "0.4"` / `env_logger = "0.11"`; `crates/umber-app/Cargo.toml:34,36` has the same two, no `tracing`. `crates/umber-app/src/main.rs:7224-7227` installs `env_logger::Builder::from_env(...).target(Pipe(log_tee)).init()` and then `log::info!`. There is no `tracing::` use anywhere under `crates/` (grep empty). `tracing` appears in `Cargo.lock:4973` only as a transitive lock entry, not a workspace/direct dependency. The claw's choice of `log::warn!`/`log::debug!` matches the tree and the brief's "no new dependencies" wall. Fix: none. (The report phrase "workspace has no tracing entry" is slightly loose re `Cargo.lock`, but true for `Cargo.toml` / direct deps.)

2. **Behavior preservation, including the E0382 clone fix — no defect (verified).** The diff is logging, comments, the manual `Debug`, the test, and one code-token change: `crates/umber-app/src/control.rs:460-463` changes `ControlRequest::RunCommand { id: cmd_id, reply }` to `ControlRequest::RunCommand { id: cmd_id.clone(), reply }`. The closure at `control.rs:458-463` is passed to `forward_ui_with` (which calls `make` once at `control.rs:560`); with `.clone()` the non-`move` closure captures `&cmd_id` rather than moving `cmd_id`, so the `Err` arm log at `control.rs:467-469` can still read `cmd_id`. The `ControlRequest` receives the identical `String` value; the only cost is one extra `String` allocation; the wire reply uses the outer request `id` (`control.rs:474`), not `cmd_id`, so no wire/reply change. The added `let port = ...local_addr()...unwrap_or(0)` lines (`control.rs:229,783`) are log-only, no early return/flow change. All other diff hunks are comments/logs/Debug/test. Fix: none.

3. **Secret hygiene sweep — clean (verified every added log line).** Added `log::*!` sites:
   - `control.rs:240` malformed auth JSON — port only, no line/payload.
   - `control.rs:257` token mismatch — port only, **no supplied token**.
   - `control.rs:259-261` non-`auth` first method — port + `method={method:?}` (Debug-escaped client string; no token).
   - `control.rs:301-304` over-limit — port + constant `MAX_REQUEST_BYTES`, no line.
   - `control.rs:317` malformed request line — port only, no raw line.
   - `control.rs:336,352,368,384,431` handler failures — port + method literal + `e` (wire error string; no token, no payload).
   - `control.rs:400,418` mesh/project — port + `{method}` (see NIT below) + `e`; path value/payload not logged.
   - `control.rs:446-448` dialog refusal — port + `cmd` from the `DIALOG_COMMANDS` constant (`control.rs:131-135`), not arbitrary client text.
   - `control.rs:467-469` command.run failure — port + `id={cmd_id:?}` (Debug-escaped) + `e`; no token/payload.
   - `control.rs:480` missing params.id — port only.
   - `control.rs:491` unknown method — port + `{other:?}` (Debug-escaped).
   - `control.rs:800` bridge busy — bridge port only.
   - `control.rs:813` child spawn failure — bridge port + `e` (os spawn error; env including `UMBER_CONTROL_TOKEN` is not included by `io::Error` Display; env set at `control.rs:733-741` and not logged).
   No log prints `token`, `supplied`, `line`, `req`, or a token-file path. Fix: none.

4. **Redaction correctness — no defect (verified).** `control.rs:626-631` `#[derive(Clone)]` on `BridgeControl`, manual `impl Debug` at `control.rs:633-641` printing `port`, `token_file`, `token: "<redacted>"`. Grep of `control.rs` shows only two derives: `Clone` (`:626`) and `Default` (`:667`, `BridgeState`). `ControlServer` (`:152`), `BridgeServer` (`:613`), `ControlRequest` (`:89`) carry no `Debug` derive/impl; `BridgeState` (`:668`) holds `Option<BridgeControl>` but has no `Debug`. Callers verified: only `main.rs:2551-2554` (storage), `main.rs:6074`? no — `main.rs:7350-7356` (construction), `main.rs:7372` (`start_bridge`); `UmberApp` (`main.rs:2408`) has no `Debug` derive; startup `eprintln!` at `main.rs:7359-7362,7378-7381` prints only port + token-file path or `${TOKEN_ENV}` name, never the token value. No other `{:?}` format path reaches a control/bridge struct. Fix: none.

5. **Test quality (`bridge_control_debug_redacts_token`) — honest and adequate (verified).** `control.rs:1307-1340`: builds sentinel token with `token_file: Some(...)`, asserts sentinel absent, `"8391"`, path, `<redacted>` present (`:1315-1324`); repeats with `token_file: None`, port 8392, second sentinel (`:1327-1339`). The `with_file` port assertion overlaps the path containing `8391`, but the no-file case pins port 8392 independently. It does not test `{:#?}` or exact full string, but the same `impl Debug` serves both; no gap that hides a leak. Fix: none.

6. **Classification table spot-check (36 rows confirmed; classes correct, anchors stale on later rows).** Current `grep -n "let _ ="` yields exactly 36 sites (27 production through line 832, 9 test-only from 923), matching the report's census. Spot-checked: `212` spawn (a) — correct; `242` auth malformed reply (b), warn at 240 — correct; `264` unauthorized reply (b), warns at 257/259-261 — correct; `306` TooLong (b), warn 301-304 — correct; `402` missing path (b), debug 400 — correct; `450` dialog refusal (b), debug 446-448 — correct; report `468` is actually `471` (command.run forward error, b, warn 467-469) — class correct, anchor off by 3 (post-battery clone fix added 3 lines); report `500` is actually `501` (success reply write, a) — correct class, anchor off by 1; report `801` is actually `802` (bridge busy, b, debug 800) — correct; report `814` is actually `815` (spawn failure, b, warn 813) — correct; report `922` is actually `923` (test `let _ = token`, a) — correct; report `1101` is actually `1102` (test `remove_dir_all`, a) — correct. All remaining post-`457` anchors are similarly shifted by +1 to +3 (`492→493`, `691→692`, `756→757`, `766→767`, `785→786`, `830/831→831/832`, `1028…1048→1029…1049`). Classes/actions are sound; anchor drift is a MINOR documentation-accuracy finding (see NEW defects). Fix: refresh the anchor column to current line numbers (or cite the log line).

7. **NEW defects (W-A1)** —
   - **MINOR — pre-auth/authed log amplification from unbounded client strings.** `control.rs:259-261` logs the full `method` from an *unauthenticated* request at `warn!`; `control.rs:467-469` logs the full `cmd_id`; `control.rs:491` logs the full `other`. Each is bounded only by `MAX_REQUEST_BYTES = 8 << 20` (`crates/umber-core/src/control.rs:26`), and logs tee to `<state>/logs/umber.log` (`main.rs:7217-7226`). A loopback client can force multi-MiB warn lines repeatedly. Not a token/secret leak and loopback-only, so not a blocker. Fix: cap logged client-supplied strings to e.g. 64 chars (or log length + escaped prefix) at `control.rs:259-261,467-469,491`.
   - **NIT — report's "client-supplied strings use `{:?}`" claim is overbroad.** `control.rs:400,418` interpolate `{method}` with Display, not `{:?}`. Currently non-exploitable because those lines are inside the `"mesh.load" | "project.open"` match arm (`control.rs:393`), so `method` is one of two literals; still, a future arm-broadening would make it raw interpolation. Fix: use `{method:?}` or the literal `"mesh.load"`/`"project.open"` there.
   - **MINOR (documentation) — report anchor drift after the dragon's clone fix.** Table rows `468,481,492,500,691,756,766,785,801,814,830/831,922,1028…1048,1101` vs actual `control.rs:471,482,493,501,692,757,767,786,802,815,831/832,923,1029…1049,1102`; E2 section cites `624-640` and test at `1306` vs actual `control.rs:626-641` and `1307`. No code impact. Fix: update the report's line anchors.

### Test honesty — W-A1
- `bridge_control_debug_redacts_token` (`control.rs:1307-1340`) genuinely pins: sentinel absent, port/path/marker present, both `token_file` Some and None shapes, matching the report's claim. Good.
- E3 logging has no automated log-capture test; the report states this explicitly and the brief permits it. Nothing is misrepresented. No test gap that could hide a leak.

---

## KILL W-A3 — status-bar paint-memory readout

1. **Behavior preservation — no defect (verified).** Diff touches `status_bar.rs`, `main.rs` exactly one added line (`git diff --numstat` = `1 0`, at `main.rs:6078`), and one attribute line in each catalog (`en-US.ftl:102`, `pt-BR.ftl:106`). `paint_bytes` is `None` when `self.state.paint` is `None` (`main.rs:6078`), same lifetime as `tile` (`main.rs:6073`), and `show()` only draws the block under `readouts.paint_memory` (`status_bar.rs:311-321`). No other behavior change in the diff. Fix: none.

2. **Formatter math — no defect (verified).** `status_bar.rs:253-256` computes `bytes as f64 / (1024.0 * 1024.0)` and `format!("{mib:.1} MiB")`. Pinned values (`:433-446`): `0 → 0.0`, `64 MiB → 64.0`, `1 MiB → 1.0`, `1.5 MiB → 1.5`, `1.5 MiB + 100 KiB = 1675264 B = 1.59765625 MiB → 1.6`, `2 MiB + 41 KiB = 2139136 B = 2.0400390625 MiB → 2.0`. All are exactly representable in binary f64 (multiples of KiB), and none is a one-decimal rounding tie. More generally, no `u64` byte count can land exactly on a tenth-MiB midpoint because `0.05 MiB = 52428.8` bytes is non-integer, so there is no tie trap at any integer byte count. Fix: none.

3. **Gating invariant — no defect (verified).** `status_bar.rs:106` sets `paint_memory: self.paint_bytes.is_some()`, not `tile.is_some()`. `show()` computes `let readouts = status.readouts()` internally (`status_bar.rs:298`) and gates the block on `readouts.paint_memory` (`:311`); `StatusSnapshot` is the only input, so the `NO_VALUE` arm (`:319`) is structurally unreachable through `readouts()`. (A caller could only bypass this by constructing `Readouts` manually, which `show()` does not accept.) Fix: none.

4. **Locale legality — no defect (verified; test pass is structural, not luck).** `.paint-memory` is under `status` in both catalogs: `assets/i18n/en-US.ftl:102` (`Paint memory`), `assets/i18n/pt-BR.ftl:106` (`Memória de pintura`), 4-space indented, kebab-case consistent with `.pen-windows-ink` / `.budget-line`. Call site `status_bar.rs:316` is `tr("status.paint-memory")`. `i18n::scan_tr_keys` (`i18n.rs:444-500`) extracts the literal; `missing_keys` (`i18n.rs:502-517`) calls `has_key`, which uses `format_in` splitting at the first `.` (`i18n.rs:236`), resolving message `status` + attribute `paint-memory`; `every_shipped_locale_covers_every_en_us_key` (`i18n.rs:768-790`) compares the same attributes across built-in catalogs. Both keys exist, so the battery's completeness test pass is explained by the key shape. Fix: none.

5. **Borrow/compile semantics in `main.rs` — no defect (verified).** `main.rs:6073` reads `self.state.paint.as_ref()` for `tile`; `main.rs:6078` takes a fresh shared borrow for `paint_bytes`; `plane_bytes` is `&self` and a pure read (`crates/umber-paint/src/paint_state.rs:3915-3929`), no mutation/logging. No borrow conflict. `StatusSnapshot` still derives `Debug, Clone, Copy, PartialEq, Default` (`status_bar.rs:58`); `Option<u64>` supports all of those, so the report's claim is accurate. Fix: none.

6. **Test honesty — formatter honest; gating test has a real gap (see below).** Exact-string formatter test (`status_bar.rs:433-446`) pins every brief value. The extended gate test (`status_bar.rs:336-361`) pins all-false initially and `paint_memory: true` after `Some(0)`, but see gap under Test honesty.

7. **NEW defects (W-A3)** —
   - **NIT — report's hand-formatting claim is factually wrong.** The report says "the longest new line is 99, `status_bar.rs:317`"; added-line lengths after stripping the diff `+` top out at 78 chars (`status_bar.rs:444`), and line 317 is 30 chars. Also `format_paint_bytes` is at `status_bar.rs:253-256` (docs `:249-252`), not `:248-256`. No code impact. Fix: correct those report lines.
   - **NIT — two adjacent comments are now partly stale.** `main.rs:1176-1180` and `crates/umber-paint/src/paint_state.rs:405-406` still say the status bar snapshot is fixed / outside, while the bar now carries the resident `plane_bytes` figure. The report explicitly flags these as deferred out-of-lock doc touches, so this is disclosed, not hidden. Fix (optional follow-up outside lock): update those two comments to say the bar carries the plain figure while the panel carries budget/refusal lines.

### Test honesty — W-A3
- Formatter test (`status_bar.rs:433-446`) pins exactly the six strings claimed, including the rounding (`1.6 MiB`) and no-early-carry (`2.0 MiB`) cases; honest.
- Gating test gap (**MINOR**): `readouts_hide_what_has_nothing_to_say` (`status_bar.rs:336-361`) sets `s.tile = Some(1001)` (`:356`) and `s.paint_bytes = Some(0)` (`:357`) together before asserting `r.uv_tile && r.paint_memory` (`:360`). Initial snapshot is `tile: None, paint_bytes: None` (`:340-342`). Thus a regression changing `paint_memory` to `self.tile.is_some()` would still pass every assertion in this test; the report's central "keyed off `paint_bytes`, not `tile`" claim is not pinned. Fix: add one assertion (or set `tile = None`) with `paint_bytes = Some(0)` and assert `s.readouts().paint_memory == true`.

---

W-A1: SHIP
W-A3: SHIP
