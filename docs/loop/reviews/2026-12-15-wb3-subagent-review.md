# W-B3 mask fill from image — subagent cross-review (round 1)

Provenance: Hermes `delegate_task` subagent `sa-0-3bea1aac` (group
wb3-review, deleg_fffd3c4f), model qwen/qwen4-35b-a3b — the SESSION's
own model lane (the pi/NIM review lane died again on queue saturation;
opencode skipped per Bessa's "Skip opencode, do the work yourself").
Author = the dragon (session model family) — SAME-FAMILY caveat:
compensated by the mandated source-verified evidence rule (every
file:line opened in the worktree), the two new tests, the green battery,
and safe-push's 8-crate gate. Full live transcript:
`~/.hermes/cache/delegation/live/deleg_fffd3c4f/task-0.log`.

Verdict: **SHIP** (2026-12-15, 381 s, 22 API calls). No BLOCKER/MAJOR.
Findings: F3 MINOR (zero-dim panic path in `mask_fill_coverage`), F9
MINOR (engine test's house vacuous-pass pattern — silent no-adapter
return; ran on this machine), F10 MINOR (no test pins invert-state
interaction; undo/redo through `QuickMaskOp` is code-review-only — a
pre-existing gap shape the fill inherits), F11 MINOR (`replace_plane`
resets invert parity on fill — inherited, fully undo-recoverable),
F12 MINOR (PNG decoder's row order vs plane rows — possible vertical
mirror; precedent-consistent with the shipped stamp-image path,
orientation owed by dogfood), plus NITs F1/F2/F4/F5/F6/F8/F13/F14.
Clean areas (end-to-end verified): the engine hook's snapshot/rejection
soundness, coverage bounds (no out-of-range reads for decoder-valid
dims), the undo-push shape vs the stroke drain (byte-identical ordering,
no double-push, same-frame coexistence order-safe), failure paths
(nothing mutates before validating), i18n key placement in both
catalogs, and test honesty (pins match the report's claims; the scorecard
delta reconciles 3,394 → 3,396).

Disposition: F3 + F5 FIXED in the micro fix-round (zero-dim guard + test
pins; Rec. 709 doc wording). F11/F12/F9/F10 RECORDED in the kill report's
Review-round section (judgment 6: the invert-parity reset is inherited
and undo-recoverable; orientation rides the pending dogfood). The
remaining NITs need no fix per the reviewer.