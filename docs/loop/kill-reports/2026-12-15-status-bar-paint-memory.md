# Kill report — status-bar paint-memory readout (Wave A, W-A3)

Date: 2026-12-15. Lock: `razul-wave-a3` (pre-registered; not touched). Files
changed: `crates/umber-app/src/status_bar.rs`,
`crates/umber-app/src/main.rs` (one construction-site line),
`assets/i18n/en-US.ftl`, `assets/i18n/pt-BR.ftl` (one key each), and this
report. Program item: absorption A6 (TextureCraft "GPU cache usage in the
status bar" as idea evidence only; no source consulted).

## What changed

### `status_bar.rs` — snapshot field

- `:82` (`StatusSnapshot`) gains `pub paint_bytes: Option<u64>` — resident
  plane bytes, `None` = no paint session. The struct still derives
  `Debug, Clone, Copy, PartialEq, Default` (an `Option<u64>` changes none of
  them).

### `status_bar.rs` — gate

- `:93` (`Readouts`) gains `pub paint_memory: bool`, declared between `pen`
  and `fps` to mirror the draw order.
- `:106` (`StatusSnapshot::readouts`) sets
  `paint_memory: self.paint_bytes.is_some()`. Rationale (also in the code
  comment): keyed off the byte count itself, not `tile`, so the group is
  open exactly when a session reported a figure — the bar can never print
  the `NO_VALUE` dash in the value slot. In practice this is the same
  lifetime as `uv_tile`, because `paint_bytes` is `Some` iff a paint
  session exists (`main.rs:6078`), and `tile` is `Some` under the same
  condition — but the two cannot drift apart if a future caller forgets one.

### `status_bar.rs` — pure formatter

- `:248-256`:

  ```rust
  pub fn format_paint_bytes(bytes: u64) -> String {
      let mib = bytes as f64 / (1024.0 * 1024.0);
      format!("{mib:.1} MiB")
  }
  ```

  One decimal, binary MiB (2²⁰ bytes — the unit `plane_bytes` /
  `PLANE_BUDGET_BYTES` accounting uses), e.g. `64.0 MiB`. No `tr()`, no
  egui, mirroring `format_fps`; the `None` case is handled at the call site
  with the `NO_VALUE` idiom, as the brief specifies.

### `status_bar.rs` — layout

- `:311-319`: gated block inserted after the pen group and before the
  right-aligned fps group, using the same separator / `label(tr(...))` /
  `value(...)` pairing as the uv / tile / pen rows:

  ```rust
  if readouts.paint_memory {
      ui.separator();
      ui.label(label(tr("status.paint-memory")));
      let bytes = status.paint_bytes.map_or_else(|| NO_VALUE.to_owned(), format_paint_bytes);
      ui.label(value(bytes));
  }
  ```

  The `NO_VALUE` arm is unreachable given the gate but keeps the call site
  total, the way `format_tile` handles its `Option`. It sits in the
  left-running group (with UV/tile/pen), not the right-aligned fps slot:
  fps is right-aligned as the single "frame" readout, while the session
  readouts read as one sequence.

### `status_bar.rs` — module docs

- `:1-3`: header readout list now `cursor UV | UDIM tile | pen source |
  paint memory | fps`.
- `:40-50`: two judgment-call bullets — what the number is (resident plane
  bytes per §1.3, not a VRAM reading; same figure the budget refusal
  quotes), and the deliberate deferral of the pipeline-cache count.
- `:85-88`: `Readouts` doc updated for the new group.

### `main.rs`

- `:6078`, one line only, inside the existing `StatusSnapshot` literal:

  ```rust
  paint_bytes: self.state.paint.as_ref().map(|p| p.plane_bytes()),
  ```

  `self.state.paint` is already read one line above at `:6073` (`tile`),
  so no new pattern is introduced; each call takes a fresh shared borrow
  that ends within the expression. `plane_bytes()` is `&self`
  (`umber-paint/src/paint_state.rs:3915`).

### Locales

- `assets/i18n/en-US.ftl:102` — `.paint-memory = Paint memory` under the
  existing `status` message.
- `assets/i18n/pt-BR.ftl:106` — `.paint-memory = Memória de pintura`.

## pt-BR draft — for the native-speaker review packet (verdict owed)

Key text as committed:

```
    .paint-memory = Memória de pintura
```

Reasoning behind the draft (not a verdict): the catalog already uses
"Memória de planos" for `layers.budget-line` (plane memory, the over-budget
line), so this key needs a distinct term for the same underlying
`plane_bytes` figure shown as a plain reading. "Memória de pintura" tracks
the English "Paint memory" and keeps the two labels separable. Native
review may prefer one term for both (that would also be a reason to align
the en labels, see below). **The pt-BR verdict is owed; nothing here claims
it.**

Side note for that same review: the en bar label is "Paint memory" while
the existing Layers budget line says "Plane memory" (`layers.budget-line`,
en-US:733) — same `plane_bytes` quantity, two names. Deliberate (one is a
reading, one is a budget alarm), but a consistency call the dragon may want
to overrule in a one-line locale edit.

## Tests added

- `status_bar.rs:430` — `paint_bytes_format_as_binary_mib_with_one_decimal`
  pins exact output strings: `0` → `"0.0 MiB"`, `64 MiB` → `"64.0 MiB"`
  (the default 4096² RGBA plane), `1 MiB` → `"1.0 MiB"` (the smallest
  preset plane, 512² RGBA), `1.5 MiB` → `"1.5 MiB"`, `1.5 MiB + 100 KiB`
  (1.59765625 MiB) → `"1.6 MiB"` (rounds, does not truncate), and
  `2 MiB + 41 KiB` (2.0400 MiB) → `"2.0 MiB"` (no early carry). Values are
  exact (power-of-two MiB and exact KiB) so no formatting-tie ambiguity is
  pinned.
- Gating: the existing `readouts_hide_what_has_nothing_to_say`
  (`status_bar.rs:334`) now also asserts `paint_memory: false` in the
  all-empty snapshot and `r.paint_memory` after setting
  `paint_bytes = Some(0)` — i.e. a zero-byte session still shows the group.

## Judgment calls

- Gate keyed on `paint_bytes.is_some()` rather than reusing `tile.is_some()`
  (the `uv_tile` gate). Same result today; self-consistent if a caller ever
  sets one without the other, and it makes the "never print `NO_VALUE` MiB"
  invariant structural.
- Placement in the left-running group (after pen) rather than a second
  right-aligned slot: the fps slot is right-aligned as the frame readout;
  the session readouts (UV, tile, memory) read as one sequence.
- Label wording "Paint memory" instead of reusing "Plane memory" from the
  budget line; flagged above for locale/naming review.
- Binary MiB, one decimal: matches the tier-1 units in the budget
  accounting (`plane_bytes`, `PLANE_BUDGET_BYTES` are byte counts) and
  resolves the smallest preset plane (1.0 MiB) without noise.
- The formatter takes `u64` (per the brief) and the call site maps `None`
  to `NO_VALUE`; `format_tile` / `format_pen` instead take `Option`. Both
  idioms exist in the file; the brief chose this one and the comment at
  `:312-314` names the reason.
- `main.rs` change limited to the one field line. The stale-looking comment
  at `main.rs:1176-1180` ("the status bar's snapshot is fixed —
  `status_bar.rs` stays outside the lock, so the LayerStack panel carries
  them") and the matching `umber-paint/src/paint_state.rs:404-406` doc were
  left untouched (out of the locked surface). Both are now only partly
  true: the bar carries the plain resident figure; the panel still carries
  the over-budget line and the last stroke refusal. Flagged for the dragon
  as a follow-up doc touch in those two files.
- No `#[allow(dead_code)]` needed: the formatter, field and gate are all
  consumed in `show()` / `main.rs`.

## UNVERIFIED (zero-cargo kill)

- No `cargo fmt --all -- --check`, `cargo clippy`, `cargo check`,
  `cargo build`, `cargo test` or run was executed. Compilation is not
  compiler-verified here.
- The i18n completeness test (`crates/umber-app/src/i18n.rs:17`, scan at
  `:270`) was **not run**. It scans `tr("…")` string literals at call sites;
  the new literal is `tr("status.paint-memory")` at
  `status_bar.rs:316`, and `.paint-memory` is present under `status` in
  both catalogs, so it *should* pass — verdict owed to the dragon's gate.
  Fluent id legality was checked by hand: `paint-memory` is kebab-case,
  consistent with the existing `.pen-windows-ink` / `.budget-line`
  attributes.
- The pt-BR bundle was not parsed by Fluent at runtime; "Memória de
  pintura" contains no Fluent-special characters (`{ } [ ] * $`), so it is
  a plain value by inspection.
- Formatting (`cargo fmt --check`) was hand-checked only: no line in the
  touched region exceeds 100 columns (the longest new line is 99,
  `status_bar.rs:317`), and `rustfmt.toml` does not exist, so the default
  100-column width applies. Brace/paren balance of `status_bar.rs` was
  counted (67/67 and 317/317) — no compiler or parser proof.
- `scripts/verify-kill.sh` was not run (it rewrites files via rustfmt and is
  outside the zero-cargo wall).
- Runtime behavior not observed: that the group appears/disappears with the
  session, that the value updates as planes materialize, and that the label
  renders in pt-BR under the current-locale bundle.
- No pixel-level `plane_bytes` expectation is pinned for this kill; the
  figure itself is `paint_state.rs`'s, unchanged, and already covered by
  that crate's existing byte-accounting tests (`paint_state.rs:8023`,
  `:8042`, `:8693`), which this kill does not run.

## Deferred (by ruling / out of scope)

- **Pipeline-cache entry count** (`umber-gpu/src/graph_eval.rs:355`
  `PipelineCache`): needs plumbing up through the evaluator for lower user
  value. Deferred by the dragon's design ruling; recorded in the
  `status_bar.rs` module docs (`:47-50`).
- **`retired_bytes` / hard-cap display** (`umber-paint/src/paint_state.rs`,
  the retired-plane accounting and `plane_hard_cap_bytes`): the nearer
  follow-up after this readout; not this kill.
- No change to what `plane_bytes()` counts, sums, or returns — the number
  is exactly the §1.3 accounting the budget refusal quotes.
- Stale comments in `main.rs:1176-1180` and
  `umber-paint/src/paint_state.rs:404-406` (see judgment calls) — left for a
  follow-up in files outside this kill's lock.
