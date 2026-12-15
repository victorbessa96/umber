# Kill brief — brush outline under the pointer in the 2D UV view (Wave A, kill W-A2)

Date: 2026-12-15. Author: Razul (dragon). Lock: `razul-wave-a2`
(already registered — do NOT call kill-locks.sh).
Program: absorption brief item B1 (TextureCraft PR #220 "2D view: draw the
brush outline under the pointer while painting" is idea evidence only — do
not fetch, do not copy; clean-room).

## Mission

Draw the brush outline (ring) under the pointer in the 2D UV view while a
paint-family tool is active, mirroring the proven 3D-viewport brush cursor.
Today the 2D view tracks the hover (`hover_uv`) and shows a status-bar
readout, but draws no brush outline; the 3D viewport already does.

## Verified anchors (authoring-time, 2026-12-15 — re-verify before editing)

- `crates/umber-app/src/uv_view.rs:121` — `UvView::ui()` signature; it
  already receives `paint: Option<&mut crate::paint_state::PaintState>`.
- `uv_view.rs:617-644` — the draw idiom: `ui.painter_at(rect)`, the canvas
  `square` (largest centered square; in UDIM mode the ACTIVE tile's cell),
  `painter.image(texture, square, ...)`.
- `uv_view.rs:199-233` — pointer mapping: `uv_from_pointer(square, pos)`,
  `ui.input(|i| i.pointer.hover_pos()/interact_pos())`.
- `crates/umber-app/src/brush_cursor.rs` public API (reuse, do not fork):
  `shape(radius_px: Option<f32>, hardness: f32) -> CursorShape` (151),
  `paint(painter: &egui::Painter, at: Pos2, shape: CursorShape)` (170),
  `screen_radius(radius_texels, texels_spanned)` (145),
  `texels_spanned(uv_a, uv_b, texels_per_uv)` (120).
- EXEMPLAR (read it first): `crates/umber-app/src/viewport.rs:1680-1691`
  (the `paint_brush_cursor` call site) and `viewport.rs:2002-2065`
  (`paint_brush_cursor` + `set_brush_cursor`) — how the on-screen radius is
  derived from brush size + hardness, and how visibility is gated (pointer
  over canvas, tool active, not another drag).

## Behavior spec

- Ring visible when: the pointer is over the UV square, a paint-family tool
  is active (mirror the exemplar's tool gating exactly), and no other
  interaction (lasso, path tool, resize/op handles) owns the pointer.
- Ring radius = the brush footprint on screen: the brush size in texels
  scaled through the drawn square (tile-local UV 0..1 maps to the tile
  texture across the square side). Use the `brush_cursor` helpers the same
  way the exemplar does; do not invent a new mapping.
- Hardness shapes the ring via `brush_cursor::shape`.
- While a stroke is active (pointer held), the ring follows the pointer
  (mirror the exemplar).
- Ring drawn with `brush_cursor::paint(painter, at, shape)` AFTER the
  texture/canvas draws so it stays on top (the 3D cursor's layering note at
  viewport.rs:141 is the precedent).
- OUT OF SCOPE: OS-cursor bitmap changes (`bitmap`/`bitmap_supported`/
  `set_brush_cursor`) stay viewport-only for this kill. In-canvas painter
  ring is the deliverable.
- Brush size/hardness source: follow the exemplar — read from the same state
  the 3D cursor reads (via the `paint` parameter or whatever the exemplar
  reaches). If the exemplar's source is not reachable from `UvView::ui()`,
  thread it the same way the 3D path does; do NOT create a new settings
  path and do NOT add parameters the caller cannot supply without a
  one-line wiring change in main.rs — if a main.rs wiring line is truly
  required, STOP and record it as owed in the report instead of editing
  main.rs (out of surface).

## Tests

Follow the existing test idioms in `uv_view.rs` (check for a `mod tests`).
The testable seams are the pure parts: the texels→screen-px radius mapping
and the visibility gating decision, if you extract them as functions. egui
painter output is not unit-testable in this repo's idiom — do NOT invent a
screenshot-diff harness. That wall is expected-by-design.

## Hard constraints

- Edit ONLY `crates/umber-app/src/uv_view.rs` and (only if a shared helper
  is genuinely needed) `crates/umber-app/src/brush_cursor.rs`, plus the
  report file. Prefer uv_view.rs-only; reuse brush_cursor's public API.
- ZERO cargo (WAVE MODE): no fmt/clippy/test/build/run. The dragon gates at
  consumption. Bash walls on locks/cargo are expected-by-design.
- No git commit/push/stash/checkout. No network. No new dependencies.
- No edits to main.rs, viewport.rs, or any other file. If the kill needs
  one, record it as owed in the report and leave it.
- No fabrication: every report claim checkable in the diff; unverified items
  in an explicit UNVERIFIED list.

## Report

Write `docs/loop/kill-reports/2026-12-15-uv-brush-outline.md`:
- What changed and where (file:line).
- The radius mapping and gating logic you mirrored from the exemplar.
- Tests added (or why the seams were not unit-testable with existing idioms).
- UNVERIFIED list (zero-cargo: everything you could not run).
- Any owed wiring (e.g. a main.rs line) deliberately left untouched.

## Definition of done

- Ring draws under the pointer in the 2D UV view with paint tools active,
  radius/hardness mirroring the 3D cursor's math, layered above the canvas.
- Hidden when the pointer leaves the square, a non-paint tool is active, or
  another drag owns the pointer.
- Pure seams unit-tested where existing idioms allow.
- Report written; only the locked files touched.