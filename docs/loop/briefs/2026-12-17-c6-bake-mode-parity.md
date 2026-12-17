# C6 Bake Mode parity check — baking visualization + neutral material (TC #413)

Date: 2026-12-17 · Base: `636b78c0be9e68028aa4cfff4d6061599980c22e` · Mode: bounded docs-only research continuation
Source of truth: `docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md` row C6 + the parity-check batch; live Umber tree at HEAD; `CLAUDE.md`; `STATE.md`; vault `projects/umber/loop-charter.md`.
Every `file:line` anchor below was re-read from the live tree at HEAD `636b78c0` before writing (the 2026-12-15 "unverified" claim was NOT carried forward — it is re-derived here).

## Verdict

**PARTIAL.** C6 bundles two surfaces from TC #413's "Bake Mode pass":

1. **Baking visualization — ALREADY-HAVE.** The viewport already displays the baked mesh maps in place of the paint, with a dedicated view mode, a View-menu picker, a B/Shift+B keyboard cycle, a toast readout, and full two-locale i18n. This half needs no action.
2. **Neutral material — GAP.** There is no neutral/clay/matcap display-material mode anywhere in the live tree. `ViewMode` has exactly four variants and none is a neutral shading mode; no `clay`/`matcap`/`shading_mode`/`preview_material` symbol or i18n key exists.

The 2026-12-15 row said "visualization/neutral material unverified." Re-derived: the visualization half is **landed and golden-pinned**; the neutral-material half is **genuinely absent**. Hence PARTIAL, not ALREADY-HAVE.

## Current evidence (file:line anchors at HEAD 636b78c0)

### Baking visualization — landed

- `crates/umber-gpu/src/view_mode.rs:157` — `pub enum ViewMode` with variant `MeshMapPreview(MeshMapKind)` at `:169`, doc'd "The baked mesh map displayed instead of the paint (always data, always bypasses the LUT)."
- `crates/umber-gpu/src/view_mode.rs:176` — `ALL_PREVIEW_KINDS: [MeshMapKind; 11]` (AO, Curvature, NormalBase, Position, Thickness, Id, Height, BentNormal, WorldSpaceNormal, Opacity, GroundPlane).
- `crates/umber-gpu/src/view_mode.rs:148`/`:152`/`:215` — `PixelSource::Bake` and `MeshMapPreview(_) => PixelSource::Bake` (preview routes the bake output, everything else the composite).
- `crates/umber-app/src/viewport.rs:3138` — `pub fn view_mode_menu`; `:3162`–`:3168` the "Mesh-map preview…" selectable (`viewmode.mesh-preview`); `:3171` the map `ComboBox` (`viewmode.map`) over `ALL_PREVIEW_KINDS`.
- `crates/umber-app/src/display_keys.rs:41` — `cycle_mesh_map` (B / Shift+B steps the baked mesh maps, wrapping); `:64` `mode_name` posts the toast.
- i18n, both locales: `assets/i18n/en-US.ftl:510` `viewmode =`, `:515` `.mesh-preview = Mesh-map preview…`, `:517` `.map = Map`, `:1152` `.toast-map = Mesh map:`; `assets/i18n/pt-BR.ftl:523`/`:528`/`:530`/`:1171` carry the same keys ("Prévia de mapa da malha…", "Mapa", "Mapa da malha:").
- `docs/specs/requirements.md:79` — the "View modes: lit / unlit single-channel solo / mesh-map preview" row is `✓ built (f1159d1)`, golden-pinned.
- Existing regressions: `crates/umber-gpu/src/view_mode.rs:436` `mesh_map_preview_routes_the_bake_output` (asserts the preview kind reports `PixelSource::Bake`); `crates/umber-app/src/viewport.rs:3980` `default_view_mode_is_lit`.
- Bake dispatch/result surfaces (context, unchanged): `crates/umber-app/src/bakes_panel.rs:3340` `bake_now`, `:3676` `start_job` (worker spawn), `:2547` `poll_job`, `:327` `BakeRecord`, `:570` `BakeLog`, `:1371` `last_records`.

### Neutral material — absent (negative evidence)

- `grep -rn -i 'clay\|matcap\|shading_mode\|shading-mode\|preview_material\|preview-material' crates/ assets/ --include='*.rs' --include='*.ftl'` → **zero hits** (the only "neutral" hits are UI-chrome theme wording `umber-gui/src/theme.rs`, bake edge-guard "neutral" texels `umber-gpu/src/bake_shaders.rs`, 2D thumbnail gray `asset_thumbs.rs`, and the `studio-neutral.png` IBL **environment** asset `umber-app/src/env.rs:16` — none is a viewport display-material mode).
- `ViewMode` (`view_mode.rs:157`–`:171`) has exactly four variants — `Lit`, `Unlit`, `Solo(SoloChannel)`, `MeshMapPreview(MeshMapKind)` — no neutral/clay shading variant.
- No `clay`/`neutral` display key in either i18n catalog (`grep -i 'clay\|neutral' assets/i18n/*.ftl` → empty).

## Gap analysis

TC #413's Bake Mode pairs a bake-output visualization with a **neutral material** so the artist judges the bake under a clean, non-painted shading. Umber covers the visualization (above) but has no neutral display-material mode: the Lit view always renders the full painted PBR material through the display LUT, and the only other modes are unlit, single-channel solo, and raw mesh-map preview. A neutral/clay mode would be a fifth `ViewMode` that shades the mesh with a flat neutral material (no paint albedo, LUT bypassed like the preview arm). It is a small, well-scoped display addition — but whether to build it is a product-scope call, recorded below rather than assumed.

## Target + acceptance criteria (only if the neutral-material half is greenlit)

This is a candidate, not a queued kill: C6 was triaged PARITY-CHECK and is not in waves A–E. If Bessa greenlights, the kill is:

**Target files (exact lock wall):**
- `crates/umber-gpu/src/view_mode.rs` — new `ViewMode::Neutral` variant (+ `mode_id`, `applies_display_lut` → `false`, `pixel_source` → composite, `VIEW_MODE_WGSL` neutral arm).
- `crates/umber-app/src/viewport.rs` — `view_mode_menu` row + readout.
- `crates/umber-app/src/display_keys.rs` — optional cycle-key wiring (or leave menu-only).
- `assets/i18n/en-US.ftl` + `assets/i18n/pt-BR.ftl` — new `viewmode.neutral` key in BOTH catalogs (the completeness test fails if en-US is missing; pt-BR is house convention).
- `docs/loop/queue.md` — landing row is added by the dragon at consumption, not by the claw.

**Exact acceptance criteria:**
1. A neutral display mode exists that shades the mesh with a flat neutral material and bypasses the display LUT (same data-bypass rule as `MeshMapPreview`, `view_mode.rs:203`–`:213`).
2. The mode is reachable from the View menu (`view_mode_menu`) and, if wired, a key; its label is `tr()`-routed in both locales.
3. Lit/Unlit/Solo/MeshMapPreview output is byte-identical when the neutral mode is not active (golden pin).
4. No paint-graph, bake-worker, or persistence behavior changes (display-only).

**Proposed test names** (house snake_case, mirroring `mesh_map_preview_routes_the_bake_output`):
- `view_mode.rs`: `neutral_mode_bypasses_the_display_lut`, `neutral_mode_is_distinct_from_preview`, `uniform_encoding_carries_neutral_mode`.
- `viewport.rs`: `view_mode_menu_exposes_neutral_row`.
- i18n: the existing catalog-completeness test covers the new key (no new name).

## Verification plan

- This commit is docs-only: `python3 scripts/check-layers.py` + `python3 scripts/scorecard.py --check` suffice (no cargo battery for a docs brief).
- If the neutral-material kill is later greenlit: the dragon runs the full battery at consumption (rustfmt/clippy `-D warnings`/`cargo test` on touched crates + the two gates), RED-GREEN on the named tests, independent review, kill report, queue row, safe-push, origin read-back.

## Walls and non-goals

- No implementation code in this commit (docs-only research continuation).
- No cargo/build/test/app launch/centralhost; no public PR; no force push; no other remote/profile.
- No edits to pre-existing docs except the single queue append; no STATE.md/coordination rewrite.
- Non-goal: re-triaging the other parity-batch rows (A1/A3/A8/B5/B6/B10/C2/C4/C5/D4/D6/D7/E1/E4/E6) — out of scope for C6. (A4 and B9 left that list because they already landed: W-B4 `a6f3342f` and W-B3 `a0d7158c`, queue rows 660/659.)
- The build/no-build decision for the neutral material is Bessa's product-scope call; this brief records the gap and the criteria, it does not open the kill.

## Runtime non-coverage

- Docs-only: no app was launched, no GPU/render run, no screenshot. The visualization verdict rests on committed source + the existing golden-pinned tests + the requirements row, not on a fresh runtime observation.
- The neutral-material gap is negative evidence (absence of symbols/keys), which is conclusive for "does a mode exist in the tree" but was not exercised at runtime (there is nothing to run).

## Disposition

- Verdict **PARTIAL** recorded; baking-visualization half ALREADY-HAVE (no action), neutral-material half a documented candidate gap.
- Brief + kill report land docs-only; one LANDED/research row appended to `docs/loop/queue.md` (numbered from the live max).
- Safe-push + origin read-back remain the origin gate for this docs commit.
