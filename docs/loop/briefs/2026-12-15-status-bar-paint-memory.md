# Kill brief — status-bar paint-memory readout (Wave A, kill W-A3)

Date: 2026-12-15. Author: Razul (dragon). Lock: `razul-wave-a3`
(already registered — do NOT call kill-locks.sh).
Program: absorption brief item A6 (TextureCraft v0.7.3 "Show GPU cache usage
in the status bar" is idea evidence only — do not fetch, do not copy;
clean-room). Dragon design ruling: the meaningful Umber analogue of TC's
compositor-cache usage is the resident paint-plane memory, not the
pipeline-cache count (deeper plumbing, lower user value; the count stays
deferred and named in the report).

## Mission

Add one status-bar readout: resident paint-plane memory (MiB), shown when a
paint session exists, mirroring the fps readout's pure-formatter + gated
label/value idiom.

## Verified anchors (authoring-time, 2026-12-15 — re-verify before editing)

- `crates/umber-app/src/status_bar.rs:48-77` — `StatusSnapshot` fields
  (cursor_uv, tile, pen, frame_dt, hints, nav, show_fps); `Readouts`
  gating struct (uv_tile, pen, fps); `readouts()` at 84.
- `status_bar.rs:217-228` — the pure-formatter idiom: `fps_from_dt` /
  `format_fps` (no tr(), no egui, `NO_VALUE` fallback, "pinned by the"
  tests per the file header at line 5).
- `status_bar.rs:271-285` — the show() label/value idiom:
  `ui.label(label(tr("status.fps"))); ui.label(value(format_fps(...)))`.
- `crates/umber-app/src/main.rs:6074` — the `StatusSnapshot { ... }`
  construction site; `self.state.paint.as_ref()` is ALREADY in scope there
  (the line above maps `p.active_tile()`).
- `crates/umber-paint/src/paint_state.rs:3915` — `pub fn plane_bytes(&self)
  -> u64` (total resident plane bytes; the OOM-refusal path quotes it).
- Locales: `assets/i18n/en-US.ftl` + `assets/i18n/pt-BR.ftl` (Fluent
  bundles). The i18n completeness test scans `tr()` STRING LITERALS at call
  sites (i18n.rs:17, 270) — the new key must appear as a literal.

## Design spec

- `StatusSnapshot` gains `pub paint_bytes: Option<u64>` (resident plane
  bytes; `None` = no paint session).
- `Readouts` gains a paint-memory gate, true exactly when a paint session
  exists (same lifetime as `uv_tile`); wire it in `readouts()`.
- Pure formatter `format_paint_bytes(bytes: u64) -> String`: MiB with one
  decimal (e.g. `64.0 MiB`); follow the `format_fps` shape and the
  `NO_VALUE` fallback idiom for the None case at the call site (formatter
  itself takes u64). Unit-test it in the existing test idiom (the fps
  formatter's pinned tests are the exemplar).
- New label key `status.paint-memory` — en-US plus a pt-BR draft following
  the catalog's existing idiom; flag the pt-BR draft in the report for the
  native-speaker review packet (its verdict stays owed; do not claim one).
- `show()` draws the gated label/value pair mirroring the fps line's
  structure and spacing.
- main.rs construction site gains:
  `paint_bytes: self.state.paint.as_ref().map(|p| p.plane_bytes())`.

## Out of scope (name them in the report as deferred)

- Pipeline-cache entry count (graph_eval.rs:356 `PipelineCache`): deeper
  plumbing through the evaluator, lower user value. Deferred by ruling.
- `retired_bytes` / hard-cap display (paint_state.rs:3723/3942): possible
  follow-up, not this kill.
- Any change to what `plane_bytes()` computes.

## Hard constraints

- Edit ONLY: `crates/umber-app/src/status_bar.rs`,
  `crates/umber-app/src/main.rs` (the construction-site line ONLY — no
  other main.rs edits), `assets/i18n/en-US.ftl`, `assets/i18n/pt-BR.ftl`
  (the new key ONLY), plus the report file.
- ZERO cargo (WAVE MODE): no fmt/clippy/test/build/run. The dragon gates at
  consumption. Bash walls on locks/cargo are expected-by-design.
- No git commit/push/stash/checkout. No network. No new dependencies.
- No fabrication: every report claim checkable in the diff; unverified
  items in an explicit UNVERIFIED list.

## Report

Write `docs/loop/kill-reports/2026-12-15-status-bar-paint-memory.md`:
- What changed and where (file:line), the formatter + gating logic.
- The pt-BR draft key text, flagged for the native-speaker packet.
- Tests added (formatter pin; gating test if the idiom exists).
- UNVERIFIED list (zero-cargo: everything you could not run, including the
  completeness test's verdict on the new literal).
- Deferred items (pipeline-cache count, retired/cap display).

## Definition of done

- The bar shows `status.paint-memory` label + MiB value whenever a paint
  session exists, nothing before; formatter pure and unit-pinned; both
  locales carry the key; construction site wired; only the locked files
  touched; report written.