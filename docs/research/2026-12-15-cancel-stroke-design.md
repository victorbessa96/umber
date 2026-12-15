# Cancel-stroke design note (absorption B2 → future kill)

Date: 2026-12-15. Author: Razul (dragon). Status: **design pass — not yet a
kill contract.** When dispatched, this note becomes the design section of the
kill brief; the brief adds lock/brief mechanics per the working protocol.

Source: absorption brief `docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md`
item B2 (Blender 5.1 commit 746c83811b, "Texture Paint strokes can be
cancelled with Esc"), under Bessa's 2026-12-15 absorb directive. B2 was held
out of Wave A as engine-scale; this note is the design pass that makes it a
bounded kill.

## Key finding: the machinery already exists

`PaintStrokeCapture` (paint_state.rs:943-964) is every live paint stroke's
per-tile undo capture: a lazily taken `before: RgbaBuffer` per touched tile
(first staged batch, "untouched tiles cost nothing") plus the `dirty:
DirtyRect` union of every staged dab footprint. `end_stroke` consumes it via
`record_paint_capture` (:4938-4946, :4973+): per-tile BEFORE/AFTER plane
readback, byte-identical skip, owner-mismatch skip, mid-stroke-resize bounds
skip, cumulative merge into the journal ("no regions means no entry").

**Cancel is a second consumer of the same capture**: restore BEFORE inside
the dirty union, drop the capture without recording. No new memory machinery;
the capture is already paid for on every stroke. The undo path proves the
restore primitive byte-exact (exact-byte goldens, census).

## Engine API: `PaintState::cancel_stroke()`

Symmetric to `end_stroke`, opposite commitment:

1. Per captured tile: restore `before` bytes into the owner plane inside the
   `dirty` union (the undo path's restore primitive). Skip loudly on owner
   mismatch, missing plane, or rect no longer fitting (the
   `record_paint_capture` skip precedents — never panic, never write a plane
   the stroke never painted).
2. Drop the conditioner's staged batches (`conditioner.reset()`; where
   `end_stroke` stages the tail, cancel discards it).
3. Drop `paint_capture` — no `record_paint_capture` call, so no journal
   entry, no merge, and the History window count is unchanged.
4. Reset stroke state: `stroking`, `stroke_frame`, `stroke_near_seam`,
   `stroke_symmetry`, `stroke_owner`, `retouch`.
5. Mask-mode / quick-mask strokes: restore the mask from `mask_stroke_before`
   (:2258-2260) using the quick-mask-undo kill's mechanism, and push NO
   `MaskUndoEvent` — a cancelled stroke never happened; generation semantics
   per that kill.
6. Empty capture (stroke staged nothing): clean close, no-op restore.
7. Owner-deleted-mid-stroke ([m7] boundary, :4903-4917): cancel must not
   double-retire; tolerate a vanished owner via skip-loudly; the per-frame
   census owns retirement.

## Out of scope for v1 (documented limits)

- **Retouch strokes (clone/smudge)**: their path records through
  `retouch::record_stroke` at `end_stroke` with cumulative merge; there is no
  per-stroke before-capture (the capture struct is paint-tool-only,
  :956-958). Esc during a retouch drag is a **no-op** — the stroke runs to
  release and is never partially committed. A retouch-cancel slice is a
  follow-up if demand or the parity batch calls for it.
- **Path tools** (`replay_path`/`replay_filled_path`): programmatic, complete
  within a frame; cancel is meaningless.
- **Lasso/fill/vector tools**: not paint strokes; their Esc handling stays.

## App-side wiring

- **Binding**: Esc while `paint.is_stroking()` → `cancel_stroke()` + latch.
  Precedence ruling: while stroking, stroke-cancel wins over the other Esc
  handlers (flyout, graph canvas, palette); when not stroking, Esc falls
  through exactly as today. The gesture is modal; the precedence decision is
  recorded here so the kill does not relitigate it.
- **Latch**: "cancelled until primary release." The user still holds LMB;
  without the latch the next frame's drag would immediately re-begin a
  stroke. Cleared on pointer release. Both input paths: the uv_view.rs 2D
  stroke block and the viewport.rs 3D stroke path.
- **W-A2 interaction (just landed)**: the brush outline gates on
  `is_stroking`; after cancel the ring reappears on hover with no change to
  W-A2's gating. No coordination needed.

## Undo / save / dirty interactions

- Journal: untouched (no entry, no merge, no generation bump beyond what
  `end_stroke` already does for committed strokes).
- Undo/redo: stack unchanged; a cancelled stroke is not undoable.
- Save/dirty flag: plane bytes are restored. If the doc dirty flag is set
  during staging, cancel leaves a benign over-flag (a save then writes
  byte-identical content); if it is set at commit only, the flag stays clean.
  The kill verifies which and records the outcome; either is acceptable.
- Autosave: no interaction beyond the above (snapshot machinery is
  byte-level).

## Test seams (for the future brief)

Engine unit tests (PaintState, existing test idiom):

- (a) begin → stage dabs → cancel: plane bytes == pre-stroke exactly;
  journal length unchanged; `is_stroking` false; capture `None`.
- (b) cancel with nothing staged: clean close.
- (c) mask-mode stroke → cancel: mask restored per the quick-mask-undo
  generation semantics; no `MaskUndoEvent` pushed.
- (d) owner-mismatch / vanished-plane tile: skipped loudly, no panic.
- (e) mid-stroke resize: out-of-bounds rect skipped (the
  `record_paint_capture` precedent).

App-side (keyboard_journeys.rs harness): Esc during a drag cancels; the latch
prevents an immediate re-stroke; release re-arms; Esc precedence when not
stroking is unchanged.

## Acceptance criteria (when this becomes a kill brief)

- `cancel_stroke()` restores exact bytes, drops capture + conditioner,
  records nothing; tests (a)-(e) green.
- Esc cancels live paint and quick-mask strokes in both views, with the
  release latch and the precedence ruling above.
- Retouch no-op documented in code and in the kill report.
- Battery green at final state; scorecard updated.

## Implementation delta (2026-12-15, landed with W-B2)

Five deviations from the original spec text, recorded per the brief's
"design note wins, differences go in the report" rule:

1. `cancel_stroke()` returns `bool` (not void): the retouch no-op ruling
   requires the shell to know whether a stroke was actually cancelled
   (latch on `true`, stand down on `false`).
2. The cancel latch lives in the ENGINE (`PaintState::stroke_cancel_latch`,
   set by `cancel_stroke`, cleared by `clear_stroke_cancel` on primary
   release), not as per-view app fields: the live `begin` entries
   (`begin_stroke`, `begin_screen_point_pressured`) refuse while latched,
   so both views inherit the release-latch with zero view-side wiring.
   Programmatic replay (`begin_stroke_styled`) is deliberately not gated.
3. The keyboard-journey test was NOT added: `keyboard_journeys.rs` is
   keyboard-only by its documented design ("the pointer is never used"),
   so a drag+Esc journey does not fit that harness. The engine seams
   (a)-(e) carry the semantics (all four landed and pass); the Esc
   binding + precedence guards in `main.rs` are compile- and suite-
   verified. A pointer-drag journey harness is an owed follow-up.

4. Layer-mask strokes are a documented v1 no-op (review F1): their dabs
   stamp the mask plane synchronously outside the capture path
   (`layer_mask_event` returns before `capture_paint_event`), so the
   capture holds no tiles to restore. They join the retouch class and
   `cancel_stroke` returns `false` for them. A before-snapshot for layer
   masks is the owed follow-up. (The original spec's "layer-mask strokes
   ride the paint capture" claim was wrong — recorded here per the
   differences rule.)
5. The reset set mirrors `end_stroke` (which leaves `stroke_near_seam`,
   `stroke_symmetry`, `stroke_owner` for the next `begin_stroke_styled`
   to overwrite), NOT Engine API item 4's literal list (review F6). Safe
   and consistent with the committed-stroke path; the code comment says
   so.

Also: the app-side clear runs once per frame at the top of `ui()` on
`!primary_down` (covers both views' release paths and the release-
outside-the-square edge).

## Anchors (verified 2026-12-15 against paint_state.rs @ 23fbd350)

- `PaintTileCapture` / `PaintStrokeCapture`: :943-964.
- `is_stroking` / `begin_stroke` / `begin_stroke_styled`: :2185-2283
  (capture opened at :2283; mask snapshots :2251-2269; retouch split
  :2270-2276).
- `end_stroke`: :4873-4962 (tail staging :4877-4891; owner-deleted [m7]
  :4903-4917; retouch record :4925-4936; paint capture consume :4938-4946;
  mask undo event :4949-4962).
- `record_paint_capture`: :4973+ (skip precedents: owner mismatch, missing
  dirty rect, unreadable/oversized tile, byte-identical).
- Capture staging (`capture_paint_event` lazy before-snapshot + footprint
  union): :6377-6411.