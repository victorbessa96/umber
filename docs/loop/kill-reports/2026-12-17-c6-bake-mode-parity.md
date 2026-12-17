# Kill report — C6 Bake Mode parity check (research, docs-only)

Date: 2026-12-17 · Session: `20261217_075431_3f7043` · Kill lock: `c6-bake-mode-parity` (brief + this report + `docs/loop/queue.md`)
Base: `636b78c0be9e68028aa4cfff4d6061599980c22e` · Lane: bounded docs-only research continuation (absorption parity-check batch, C6 row).

## What this was

A bounded parity check of absorption candidate C6 (`docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md:97` — "Bake Mode pass: baking visualization, neutral material (TC #413)", triaged PARITY-CHECK with "visualization/neutral material unverified"). Per the batch rule (brief `:182-190`: "Each check produces a short dated note; only what is genuinely missing gets an ABSORB kill"), the 2026-12-15 claim was NOT trusted: every surface was re-scouted and every anchor re-derived against HEAD `636b78c0` before writing.

## Pre-flight (tree contention)

- HEAD = `636b78c0` = the constraint base; `git status --porcelain` clean; branch master.
- Lock registry `/tmp/umber-kill-locks/` empty; no cargo/rustfmt/clippy processes; queue.md mtime 06:56 (pre-session, from the W-B4 landing commit `636b78c0` itself). No sibling owned the tree → proceeded.
- Kill-lock registered BEFORE any edit on exactly the three authorized paths; `kill-locks.sh check` on all three returned clear first.

## Verdict

**PARTIAL** (full evidence + acceptance criteria in `docs/loop/briefs/2026-12-17-c6-bake-mode-parity.md`):

- **Baking visualization: ALREADY-HAVE.** `ViewMode::MeshMapPreview` (`crates/umber-gpu/src/view_mode.rs:169`, 11 preview kinds `:176`, `PixelSource::Bake` routing `:215`), View-menu picker + map combo (`crates/umber-app/src/viewport.rs:3138`, `:3162-3178`), B/Shift+B cycle (`crates/umber-app/src/display_keys.rs:41`), toast (`:64-71`), i18n in both locales (`assets/i18n/en-US.ftl:515`/`:517`/`:1152`; `assets/i18n/pt-BR.ftl:528`/`:530`/`:1171`), requirements row ✓ built (`docs/specs/requirements.md:79`), golden-pinned (`view_mode.rs:436`).
- **Neutral material: GAP.** Zero `clay`/`matcap`/`shading_mode`/`preview_material` symbols or i18n keys in `crates/` + `assets/`; `ViewMode` has exactly four variants, none neutral. The 2026-12-15 "unverified" claim is resolved: visualization landed, neutral material genuinely absent.

## Gates not run (declared)

Docs-only: no cargo fmt/clippy/test/build, no app launch, no centralhost — per the constraint file's forbidden moves and the wave-ops rule that docs-only commits skip the cargo gates. Ran instead: `python3 scripts/check-layers.py` and `python3 scripts/scorecard.py --check` (receipts below).

## Gates run

- `python3 scripts/check-layers.py` — PASS (exit 0).
- `python3 scripts/scorecard.py --check` — PASS (exit 0; scorecard unchanged at 3,405 — docs-only commit).
- Self-review: every file:line claim in the brief re-grepped against the live tree at HEAD before commit (anchors `view_mode.rs:157/169/176/203/213/215/436`, `viewport.rs:3028/3138/3162/3164/3171/3980`, `display_keys.rs:41/64`, `bakes_panel.rs:327/570/1371/2547/3340/3676`, `en-US.ftl:510/515/517/1152`, `pt-BR.ftl:523/528/530/1171`, `requirements.md:79`, absorption brief `:97`/`:182-190`). Two corrections made during self-review: the golden-test citation pinned to `view_mode.rs:436`, and the non-goal row list corrected (B9 dropped — it already landed as W-B3 `a0d7158c`, row 659; A4 likewise, W-B4 `a6f3342f`, row 660).

## UNVERIFIED list

- No runtime/GPU verification: the app was not launched; the visualization verdict rests on committed source + existing golden tests + the requirements row.
- TC #413's exact upstream semantics were not re-fetched (external source; the brief's row is the commissioned scope). The neutral-material interpretation ("flat neutral display shading for judging bakes") is recorded as such in the brief's gap analysis.
- Whether the neutral-material gap is worth building is Bessa's product-scope call — the brief carries exact acceptance criteria + lock wall + proposed test names for a future greenlit kill, and deliberately does NOT open it.

## Deviations

None. Scope held to the constraint file: docs-only, three paths, one queue row numbered from the live max (660 → 661), no existing rows edited.

## Disposition / next

- Queue row 661 appended (LANDED/research). Commit + safe-push + `git ls-remote origin master` read-back are the origin gate for this docs commit; receipts recorded in the queue row and the landing summary.
- Owed follow-ups: none for C6 itself (visualization needs no action; neutral material awaits a Bessa ruling). The remaining parity-batch rows (A1/A3/A8/B5/B6/B9/B10/C2/C4/C5/D4/D6/D7/E1/E4/E6) stay open for their own checks.
