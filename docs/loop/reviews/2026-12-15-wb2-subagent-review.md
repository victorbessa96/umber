# W-B2 cancel-stroke — subagent cross-review (round 1)

Provenance: Hermes `delegate_task` subagent `sa-0-79e85706` (group
wb2-review, deleg_85f83cca), model qwen/qwen4-35b-a3b — the SESSION's
own model lane (the pi/NIM review lane was 503-saturated again;
opencode was skipped per Bessa's "Skip opencode, do the work yourself").
Author = the dragon (session model family) — SAME-FAMILY caveat:
compensated by the mandated source-verified evidence rule (every
file:line opened at HEAD 52eee96a), the four engine tests, the green
battery, and safe-push's 3-crate gate. Full live transcript:
`~/.hermes/cache/delegation/live/deleg_85f83cca/task-0.log`.

Verdict: **FIX-FIRST** (2026-12-15, 518 s, 26 API calls). Findings:

- F1 MAJOR — layer-mask strokes not restored on cancel; the doc claimed
  capture coverage ("ride the paint capture like any other" — false:
  `layer_mask_event` stamps the CPU plane synchronously and returns
  before `capture_paint_event`, so the capture holds no tiles).
- F2 MINOR — the kill report described a phantom control-channel latch
  edge (no control command begins a stroke; grep-verified).
- F3 MINOR — seam (e)'s bounds-mismatch half and (d)'s owner-mismatch
  half were inspection-only, but labeled as landed.
- F4 NIT — tests (a)/(c) could pass vacuously (no pin that the cancelled
  stroke actually staged/stamped).
- F5 NIT — retouch-during-flyout/popup Esc interaction unrecorded.
- F6 NIT — reset-set deviation from the design note's item 4 unrecorded.

Areas verified CLEAN (end-to-end traces): restore ordering (flush-before-
reset is safe — dabs publish during extend, `read_plane` drains the GPU
queue first, restore writes land FIFO last, `conditioner.reset()` is pure
CPU drop, nothing can publish after the restore); Esc-with-primary-up
coherence (cancel-then-clear same frame honours the explicit Esc); 3D
Ctrl+drag under the latch (inert until release, camera released, no
double end_stroke); mask sync/overlay invalidation (`mask_synced` clear +
generation-keyed overlay rebuild — no stale state); skip-loudly parity
with `record_paint_capture` (conditions identical; cancel warns where
record is silent, as the brief demands); main.rs scope/order
(`stroke_ate_esc` same fn body as both guards; clear before every panel);
core test honesty (byte-exact restore, journal untouched, generation
signal, no event, loud skip — pinned, with F3/F4 caveats).

Disposition: ALL SIX FIXED/RECORDED in the fix round (see the kill
report's Review-round section and the design note's delta items 4-5).
The fix round re-batteries before landing.