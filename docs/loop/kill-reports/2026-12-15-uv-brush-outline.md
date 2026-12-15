# Kill report — W-A2: brush outline under the pointer in the 2D UV view

Date: 2026-12-15. Lock: `razul-wave-a2`.
Files touched: `crates/umber-app/src/uv_view.rs` and this report only.

## What changed and where

`crates/umber-app/src/uv_view.rs`:

- **Module docs (lines 6-14):** records the W-A2 brush-outline contract,
  the tile-local linear UV→screen mapping, the gating judgment calls, and
  that the OS cursor bitmap stays viewport-only.
- **Shared pointer read (lines 209-214):** the existing `hover_uv` read now
  binds `pointer_pos` once (`ui.input(|i| i.pointer.hover_pos())`) and reuses
  it for the ring, so the ring and status-bar hover see the same pointer.
- **Non-paint tool-ownership tracking (lines 231-236, 558-562):** a
  `tool_owns_pointer` flag starts from the polygon-fill lasso's armed state
  (`tool_armed`) and is OR-ed with the path editor, vector editor, mirror
  handle, path point/handle, and vector handle active flags from the paint
  interaction block.
- **Canvas draw reborrow (line 649):** `if let Some(paint) = paint` became
  `paint.as_deref_mut()` so the `paint` parameter remains available for the
  outline draw after the canvas/overlays. Behavior of the canvas callback is
  unchanged.
- **Outline draw (lines 875-892):** drawn after the canvas texture, quick-mask
  overlay, wireframe, symmetry guides, UDIM grid, lasso overlay, path overlay
  and vector overlay, so it stays on top (the 3D cursor's layering precedent).
  It reads brush size/hardness from the live `PaintState` passed by the
  existing `paint` parameter — no new settings path and no caller/main.rs
  change. It computes the active channel's texel density with
  `paint.texels_per_uv_for_channel(paint.active_tile(), paint.active_channel())`,
  builds the shape with `brush_cursor::shape(radius, paint.brush_hardness())`,
  and draws with `brush_cursor::paint(&painter, pos, shape)`.
- **Pure helpers (lines 1198-1233):** `uv_brush_radius_px` and
  `brush_outline_shown`.
- **Tests (lines 1393-1437):** two unit tests in the existing `mod tests`.

## Radius mapping and gating mirrored from the 3D exemplar

Exemplar: `crates/umber-app/src/viewport.rs:2081-2194`
(`paint_brush_cursor` and `cursor_radius_px`).

- **Radius mapping:** the 2D UV view's drawn `square` maps tile-local UV 0..1
  across its side; the active tile/channel's texel density is
  `texels_per_uv_for_channel`, the same L2 source the 3D cursor reads. The
  helper takes a `brush_cursor::PROBE_PX` probe across the square, passes the
  UV span through `brush_cursor::texels_spanned`, then feeds the result to
  `brush_cursor::screen_radius(paint.brush_radius_texels(), span)`. Because
  the 2D UV map is linear/uniform, one probe is exact (no seam/occlusion
  variance to combine); the shared helpers keep the formula, `MIN_RING_PX`
  crosshair rule and `MAX_RING_PX` clamp identical to the 3D path.
- **Hardness:** `brush_cursor::shape(radius, paint.brush_hardness())`, so the
  rim/core ring look matches 3D.
- **Visibility gating:** mirrors the exemplar's hover/tool/chord behavior:
  pointer over the paintable square; a paint session active; Alt-hold hidden
  (`mods.alt` in 3D — clone-source / material-pick chords stand down here);
  no non-paint interaction owning the pointer (lasso/fill capture, path
  editor, vector editor, mirror/path/vector handle drags). A live paint
  stroke deliberately does **not** hide the ring, so it follows the pointer
  while held, as in 3D.
- **Deliberate divergence (judgment call):** the 3D exemplar's
  `paint.projection().viewport_paints()` gate is **not** applied. That gate
  hides the 3D cursor when the projection is `Uv`-only because the 3D
  viewport does not paint then; the 2D UV view paints in both projection
  modes (`PaintProjection` docs), so gating it there would hide the ring in
  the only painting surface in `Uv` mode.

## Tests added

Both are pure-helper tests in `uv_view.rs`'s existing `mod tests` idiom; no
screenshot/kittest harness was invented (egui painter output is not
unit-testable in this repo's idiom).

1. `uv_brush_radius_scales_texels_through_the_square` — pins 24 texels over a
   200 px square at 1000 texels/UV = 4.8 px, the 1:1 512 px/512 texel case =
   24 px, the zoomed 2 px/texel case = 48 px, the `MAX_RING_PX` clamp, and
   `None` for zero-width square / zero density (which `shape` maps to the
   crosshair).
2. `brush_outline_gates_pointer_paint_alt_and_other_tools` — checks the
   visibility truth table: visible only with pointer in square, paint
   present, no other tool owning the pointer, and Alt up.

## UNVERIFIED list (zero-cargo wave mode)

- No `cargo check`, `cargo clippy`, `cargo test`, `cargo fmt`, or
  `verify-kill.sh` was run; compile correctness, clippy `-D warnings`, test
  results, and rustfmt cleanliness are unverified.
- No runtime/GPU check of the drawn ring in the live app: layering over the
  texture/wireframe, follow-during-stroke behavior, UDIM active-cell ring
  positioning, and the actual egui painter appearance were not run. The
  pointer source (`PointerState::hover_pos`) was checked against the vendored
  egui 0.36.2 source (`input_state/mod.rs:1316` returns `latest_pos`) but not
  exercised in a how-to-run session.
- Non-square tile textures use the active channel's width density
  (`texels_per_uv_for_channel` returns `.0`, same as the 3D exemplar); the
  resulting aspect approximation is inherited from the exemplar and not
  visually checked.

## Owed wiring / deliberately left untouched

- **Pick / IdMask tool gating:** the 3D exemplar also hides the ring when
  `pick_armed` or `idmask_armed` (viewport-only flags set in
  `main.rs:698-699` / `main.rs:744-745`). `UvView::ui` receives no toolbar
  `ToolKind` or those flags, and `PaintState` does not carry them; hiding the
  UV ring while Pick or IdMask is armed would need a one-line main.rs wiring
  (passing the strip tool state / two bools into `UvView::ui`). Per the
  brief's main.rs wall this was **not** edited; all non-paint tools reachable
  from `UvView::ui` (lasso/fill, path, vector editing, handle drags) are
  gated.
- **OS cursor bitmap:** `brush_cursor::bitmap` / `bitmap_supported` /
  `set_brush_cursor` / OS cursor hiding stay viewport-only per the brief; the
  UV view draws only the in-canvas painter ring.
