# Wave A review — W-A2 brush outline (flint seat, round 1)

Provenance: opencode `flint-v1.1-free` (canaried live 2026-12-15), read-only
adversarial review dispatched by Razul (dragon). Author seat: opencode
`deepseek-v4.1-flash-free` — different-family requirement MET. Verdict: SHIP
(final line of body, verbatim below, unsanitized).

Dragon disposition at landing: NEW-defect (a) stale comment FIXED
pre-landing; (b) report line-drift recorded; (c) tuple-pattern idiom,
(d) ring-without-tool-armed, (e) hover-only handles — judgment calls
recorded, no code change. MAJOR finding 8 (Pick/IdMask owed main.rs wiring)
stands as owed, recorded in the kill report. Test-honesty gaps (crosshair
pin, MIN_RING sub-case, remaining truth-table rows) recorded as optional
hardening. Battery green at final state.

---

I'll start by gathering the diff, the brief, the kill report, and the relevant source files.
# Cross-review of W-A2 diff (`crates/umber-app/src/uv_view.rs`, +123/-3)

## Findings

1. **Compile-risk audit: PaintState accessor signatures** — Severity: NIT — Evidence: `texels_per_uv_for_channel(&self, tile: u16, channel: &str) -> f32` (crates/umber-paint/src/paint_state.rs:1966), `brush_radius_texels(&self) -> f32` (:5394), `brush_hardness(&self) -> f32` (:5439), `active_tile(&self) -> u16` (:5445), `active_channel(&self) -> &str` (:1807). The call at crates/umber-app/src/uv_view.rs:892 (`paint.texels_per_uv_for_channel(paint.active_tile(), paint.active_channel())`) matches; `texels_per_uv_for_channel` returns `.0` (width) of the channel's size tuple (:1968). Fix: none.

2. **Compile-risk audit: `brush_cursor` public API** — Severity: NIT — Evidence: `PROBE_PX` is `pub` (crates/umber-app/src/brush_cursor.rs:52), `texels_spanned(uv_a: [f32;2], uv_b: [f32;2], texels_per_uv: f32) -> Option<f32>` (:120), `screen_radius(radius_texels: f32, texels_spanned: f32) -> f32` (:145), `shape(radius_px: Option<f32>, hardness: f32) -> CursorShape` (:151), `paint(painter: &egui::Painter, at: Pos2, shape: CursorShape)` (:170). All match the uses at uv_view.rs:1214-1215, 894, 895. Fix: none.

3. **Compile-risk: painter scope and the tuple-pattern `if let`** — Severity: NIT — Evidence: `let painter = ui.painter_at(rect);` is at crates/umber-app/src/uv_view.rs:641 and is in scope at the outline (uv_view.rs:895 uses `&painter`). The pattern at uv_view.rs:889 `if let (true, Some(paint), Some(pos)) = (outline_shown, paint.as_deref(), pointer_pos)` is syntactically valid (bool literals are allowed in tuple patterns); `paint.as_deref()` on `Option<&mut PaintState>` → `Option<&PaintState>` is proven by the pre-existing use at uv_view.rs:633. Fix: none (compiles); if style is a concern: rewrite as `if outline_shown { if let (Some(paint), Some(pos)) = (paint.as_deref(), pointer_pos) { … } }`.

4. **Compile-risk: `as_deref_mut()` reborrow at the canvas draw** — Severity: NIT — Evidence: uv_view.rs:649 `if let Some(paint) = paint.as_deref_mut()`; single reborrow, no double mutable borrow; the callback call inside is unchanged (same args: `paint.paint_target()`, `square`, `display_lut`, `UvPresent`); the reborrow of the `paint` local ends at the block, so the later `paint.as_deref()` at uv_view.rs:889 is fine. The idiom `if let Some(x) = opt.as_deref_mut()` is used pervasively (e.g. main.rs:675). Fix: none.

5. **Radius math: `uv_brush_radius_px` vs the `brush_cursor` helpers** — Severity: NIT — Evidence: uv_view.rs:1211-1216: `probe_uv = PROBE_PX / square.width()`; `span = texels_spanned([0.5,0.5], [0.5+probe_uv, 0.5], texels_per_uv)` = `probe_uv * texels_per_uv = PROBE_PX * texels_per_uv / width`; `screen_radius(radius_texels, span) = radius_texels * PROBE_PX / span = radius_texels * width / texels_per_uv`. The exemplar (viewport.rs:2186-2194) probes ±`PROBE_PX` through `pick_uv` and combines; for the linear, uniform 2D map the single-probe span equals the combined span. The dragon's arithmetic checks out: 24 texels / 200 px / 1000 tUV = 4.8 px; 512 tUV / 512 px = 24 px; 512 tUV / 1024 px = 48 px. Fix: none.

6. **MAX_RING_PX clamp and MIN_RING crosshair for the pinned degenerate cases** — Severity: NIT — Evidence: `screen_radius` clamps with `.min(MAX_RING_PX)` (brush_cursor.rs:145-146, `MAX_RING_PX = 4096.0` at :59); zero-width square → `probe_uv = 8.0/0.0 = inf` → `texels_spanned` returns `None` (uv_view.rs:1213-1214, texels_spanned :120 rejects non-finite); zero density → `texels = 0` → `None`; `shape()` maps `None` (and any `Some(r)` with `r < MIN_RING_PX = 3.0`, brush_cursor.rs:151-165) to `CursorShape::Crosshair`. The test pins `None` for both degenerate inputs (uv_view.rs:1425-1432). Fix: none.

7. **Gating chain completeness for UvView-reachable interactions** — Severity: NIT — Evidence: seed `tool_owns_pointer = tool_armed` (uv_view.rs:236); fold at uv_view.rs:558-562: `handle_active || path_point_active || path_armed || vector_armed || vector_handle_active`. Covers: lasso/fill (`tool_armed`, :230), path editor (`path_armed`, :298), vector editor (`vector_armed`, :385), mirror handle (`handle_active`, set at :283/:292), path point/handle (`path_point_active`, set at :321/:328/:357/:378), vector handle (`vector_handle_active`, set at :418/:423/:432/:438/:448). The paint surface (uv_view.rs:262) and a live stroke are deliberately not gated (ring follows the pointer). Fix: none.

8. **Gap: Pick/IdMask not in the chain** — Severity: MAJOR — Evidence: `UvView::ui` signature (uv_view.rs:134-152) takes no pick/idmask flags (main.rs's call passes none); the 3D exemplar hides the ring for them (crates/umber-app/src/viewport.rs:2094 `if self.pick_armed || self.idmask_armed || !paint.projection().viewport_paints() { return; }`). Fix: none — owed; requires main.rs wiring to pass `pick_armed`/`idmask_armed` into `UvView::ui` (recorded in the kill report).

9. **Gap: hover-only handle states don't hide the ring** — Severity: MINOR — Evidence: mirror `handle_active` only on click/drag (:283, :292); path size/opacity handles set `path_point_active` only on drag (:351-353, :372-374); vector anchor handles set `vector_handle_active` only on click/drag/finish (:418, :423, :432, :438), not on hover. Fix: "if hover counts as ownership, add hover flags for the mirror strip, the path size/opacity handles and the vector anchor handles and OR them into `tool_owns_pointer` (uv_view.rs:558-562)".

10. **Gap: tool-armed-broad hide** — Severity: MINOR — Evidence: `path_armed` (:298) and `vector_armed` (:385) are OR'd into `tool_owns_pointer` unconditionally (uv_view.rs:560-561), so the ring hides whenever those tools are merely armed, not only while an interaction owns the pointer. Fix: none — recorded judgment call (conservative reading); if strict conformance is required, gate the OR on active interaction state instead.

11. **Alt gate reasoning** — Severity: NIT — Evidence: the UV view uses Alt for the clone-source chord (uv_view.rs:533) and the material pick is the ctrl+alt+click path that early-returns (uv_view.rs:245-247); the ring gate hides whenever Alt is held (uv_view.rs:880-888 via `brush_outline_shown`). Mirrors the 3D `if navigating || mods.alt { return; }` (crates/umber-app/src/viewport.rs:2159). Sound. Fix: none.

12. **Projection divergence (the deliberate divergence)** — Severity: NIT — Evidence: PaintProjection docs state "The UV view paints in both modes" (crates/umber-paint/src/paint_state.rs:478-480) and the `Uv` variant doc says pointer positions are already UVs (the 2D UV view) (:439-441); `viewport_paints()` gates only the 3D viewport (viewport.rs:2094). The UV view panel dispatch has no projection condition (main.rs:831). Fix: none.

13. **Behavior preservation** — Severity: NIT — Evidence: pointer read hoisted to one `let pointer_pos = ui.input(|i| i.pointer.hover_pos())` (uv_view.rs:211) and reused for `hover_uv` (212-214) and the outline; the canvas reborrow (649) leaves the callback arguments unchanged; the diff touches nothing else in `ui()`. Fix: none.

14. **Test honesty** — Severity: MINOR — Evidence: tests at uv_view.rs:1399-1437 pin 4.8/24/48 px (within 1e-4), the `MAX_RING_PX` clamp (`Some(MAX_RING_PX)`), and `None` for the zero-width square and zero density; the gating test pins 5 of the 16 truth-table rows. Gaps listed in the test-honesty section. Fix: "extend the radius test with a sub-MIN_RING case asserting `shape(None)`→`Crosshair` and `shape(Some(r<3.0))`→`Crosshair`; extend the gating test to cover the remaining truth-table rows."

## NEW-defect section

- (a) uv_view.rs:632 — stale comment "Read before `paint` is consumed by the canvas callback below."; paint is now reborrowed (`as_deref_mut()`), not consumed.
- (b) Kill report line drift: report says module docs 6-14 (actual 6-17), pointer read 209-214 (actual 211-214), outline draw 875-892 (actual 875-895), pure helpers 1198-1233 (actual 1202-1234), tests 1393-1437 (actual 1399-1437).
- (c) uv_view.rs:889 — the `if let (true, Some(paint), Some(pos)) = (outline_shown, paint.as_deref(), pointer_pos)` idiom is valid but fragile/obscure; it also evaluates `paint.as_deref()` and copies `pointer_pos` even when `outline_shown` is false.
- (d) The ring's visibility gate uses paint-session presence (uv_view.rs:885) rather than an explicit paint-family tool-armed flag, so the ring shows with no tool armed; mirrors the exemplar's gate. Judgment call, recorded in the report.
- (e) Hover-only handle states don't hide the ring (mirror strip, path size/opacity handles, vector anchor handles).

## test-honesty section

Pinned and correct: the three scale cases (4.8 / 24 / 48 px), the `MAX_RING_PX` clamp (4096), and `None` for the zero-width square and zero density.
Gaps: (1) the report's claim "None for zero-width square / zero density (which shape maps to the crosshair)" is not asserted — no test calls `brush_cursor::shape` to assert the `Crosshair` mapping; (2) no pin that a measured `Some(r)` with `r < MIN_RING_PX` (3.0) yields `Crosshair`; (3) the gating test samples 5/16 truth-table rows (missing e.g. `(true,false,true,false)`, `(false,true,true,true)`, `(true,true,true,true)`); (4) the `tool_owns_pointer` OR chain (uv_view.rs:558-562) is not unit-tested (needs UI interaction).

SHIP
