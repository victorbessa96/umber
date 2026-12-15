# Kill report: W-B3 mask fill from image (2026-12-15)

Author: **Razul (dragon, direct)** per Bessa's standing "Skip opencode, do
the work yourself" instruction (deepseek free-tier exhausted; the review
seat runs as a subagent on the session model lane).

Contract: `docs/loop/briefs/2026-12-15-mask-fill-image.md`. Absorption B9 /
TextureCraft #373 ("Mask Fill effects can take an image source").

## What changed

- **crates/umber-paint/src/paint_state.rs**: `fill_quick_mask_tile(tile,
  values) -> Option<(String, QuickMask, QuickMask)>` — the engine hook.
  Replaces a tile's quick-mask plane through `QuickMask::replace_plane`
  (the existing bulk-write primitive; length-checked, generation-bumping,
  inversion-reset), returns set name + before/after whole-mask snapshots
  for the shell's one-undo-step event. `None` on length rejection with the
  live mask untouched. Applies through `restore_quick_mask` (insert +
  `mask_synced` invalidation — the mask-undo path's own primitive).
- **crates/umber-app/src/brush_panel.rs**: "Fill from image…" button in the
  quick-mask section next to Invert/Clear; `quick_mask_rows` now returns
  the click; `BrushPanel::mask_fill_requested` flag + `show()` drain;
  `mask_fill_coverage()` — pure luminance (0.2126R+0.7152G+0.0722B over
  the sRGB bytes) nearest-resampled to the target plane, with a pinned
  unit test.
- **crates/umber-app/src/main.rs**: top-of-`ui()` drain of the request
  flag (the `take_home_action` split) → `mask_fill_from_image()`: rfd PNG
  picker → `read_png_rgba8` → coverage → engine hook → ONE undo step
  (history row + `QuickMaskOp::from_event(MaskUndoEvent)` push, mirroring
  the stroke-event drain verbatim). Decode/reject failures report via
  `notify_error` and leave the mask untouched.
- **assets/i18n/{en-US,pt-BR}.ftl**: three keys each —
  `brush.quick-mask-fill-image` (button), `brush.quick-mask-fill-images`
  (dialog filter, tr()-routed after the i18n guard test caught the raw
  literal), `notice.mask-fill-failed`. pt-BR strings ride the pending
  native-speaker packet.
- **Tests**: engine seam (plane replaced, generation bumped, snapshots
  sound, wrong-length rejected without touching the live mask, restore
  puts the before snapshot back) + coverage seam (luminance values,
  nearest resample) + the i18n guard passing with the catalog key.

## Judgments recorded (differences rule)

1. v1 source: PNG only; EXR decode exists (`read_exr_rgba_f32`) and is a
   trivial follow-up.
2. v1 coverage: luminance; the alpha-channel source is a follow-up.
3. v1 extent: the ACTIVE TILE's plane; full-UDIM extent mapping of the
   image is a follow-up.
4. Quick-mask targets only; layer-mask fills stay deferred (the same
   outside-the-capture-path shape W-B2's review F1 exposed for strokes).
5. Wall growth: `main.rs` + both ftl catalogs joined the brief's wall —
   the dialog/history/undo services live in the shell, and the strings
   need catalog keys (the W-A3 catalog precedent).

## Gates

Battery runs 1-4; the gates caught three defects, all fixed: (1) E0382
use-after-move in the engine test (`restore_quick_mask` takes the mask by
value — generation captured before the move); (2) `read_png_rgba8` returns
`Result`, not `Option` (`Ok` pattern); (3) the i18n single-word-literal
guard flagged `add_filter("Images", …)` — routed through `tr()` with a new
catalog key. Final state: fmt canonical, layers PASS, scorecard updated
3,394 → **3,396**, `clippy -p umber-app -p umber-paint --all-targets -D
warnings` EXIT 0, `cargo test -p umber-app` EXIT 0 (i18n guard green),
`cargo test -p umber-paint` EXIT 0 (unchanged paint bytes since that run).

verify-kill: paint_state.rs braces 1620/1620 PASS, brush_panel.rs 491/491
PASS, fmt clean, doc-attachment clean, matches!-arity clean, lock audit
PASS on every dirty file. main.rs braces 1576/1577 FAIL — the
pre-existing diff-of-1 artifact, dispositioned for the third time (W-A2 at
1562/1563, W-B2 at 1567/1568; the same HEAD-rooted imbalance, and W-B3's
additions are brace-balanced at +9/+9). Clippy `-D warnings` and the full
suites compiled and ran the file green twice this kill — a truly
unbalanced file cannot compile.

## UNVERIFIED

- The live picker flow (dialog → decode → fill → undo): compile + suite
  verified only; no app session this kill. Runtime confirmation rides the
  next dogfood resume (with W-B2's Esc-cancel check).
- Full-UDIM extent mapping, alpha source, EXR input, layer-mask fill: all
  recorded follow-ups above, none attempted.
- Catalog observation: `.quick-mask-hint-more` says the mask "is not
  undoable", while mask strokes AND this fill push real undo steps through
  `mask_undos`. Pre-existing text; owned by the native-speaker packet.

## Owed

- Runtime dogfood confirmation (picker flow + W-B2's Esc cancel).
- EXR input, alpha-channel source, full-UDIM extent, layer-mask fill.