# Absorption brief — TextureCraft v0.7.4 + nightlies → Umber (wave 2; completes the 2026-12-15 program)

Date: 2026-12-30. Author: Razul. Commissioned by Bessa (2026-12-30):
"Have the Umber project absorb all the updates and advantages from
Texturecraft, be complete and in-depth."

This brief EXTENDS and COMPLETES the 2026-12-15 program
(`2026-12-15-texturecraft-blender-absorption.md`, which triaged TC
v0.6.0–v0.7.3 + Blender 5.1–5.3 into waves A–E). Wave 1 of that program
landed (W-A1/A2/A3 control-hardening + brush-outline + status-line;
W-B2 cancel-stroke; W-B3 mask-fill-from-image; W-B4 lazy-tile-load;
parity verdicts C6/B5/E6). The remainder of that program (parity batch
tail + waves B–E) stays queued and is carried here, not re-triaged. This
brief triages the NEW TextureCraft surface shipped AFTER the 12-15 wave:
**v0.7.4 (stable, 2026-12-18) plus the v0.7.4 nightlies through
d81788b (2026-12-29)**.

## Sources (evidence, fetched 2026-12-30)

- `storytold/texturecraft` cloned at `~/.hermes/cache/scratch/tc`
  (blobless), `git log v0.7.3..origin/main` = **917 commits**. The bulk is
  the craft-libs framework port (mesh/UV/camera moved into the shared
  craft-libs ecosystem) plus a revert storm — NOT absorbable surface for
  Umber (different crate layout; craft-libs is TC's own ecosystem). The
  USER-FACING delta is filtered below.
- `TextureCraft v0.7.4` release notes (tag `a9bcffc`, released 2026-12-18,
  "Latest"): autosave-copy recovery, shift-select bake sets + per-set
  distance preservation, dropped-image Import Resources, Windows Ink pen
  retention, macOS native menus + Dock icon, zoom-axis choice + recorded
  alternate shortcuts, GPU-packed glTF ORM export.
- Nightlies `v0.7.4-nightly.20261218..20261229` (through `d81788b`):
  lassoFill tool, background project open, Baking-set check/visibility/solo
  menus + bindable cage/high-poly toggle, Levels-tab robustness, glTF
  secondary-UV-set fidelity, USD-import diagnostics, normal-mixing Replace
  semantics, material-blend-with-mask, packaging (MSI per-user/machine,
  deb/rpm repo), ACCESSIBILITY.md, CI actions.lock.
- Umber ground truth (2026-12-30): `STATE.md` (spine 2026-11-28), live repo
  greps, `docs/loop/queue.md` (last row 664), HEAD == origin/master
  `a88cbf5b`, tree clean, no locks, no live siblings, /tmp 8%.

## Legal posture (unchanged from 12-15)

- TextureCraft is **MIT OR Apache-2.0**. Permissive: code-level absorption
  is legally viable with attribution; Umber (GPL-3.0-or-later) may accept
  MIT/Apache code (one-way compatible). Default posture remains
  **clean-room behavior absorption**: re-implement against Umber's
  architecture, cite TC PR/commit numbers as idea evidence, never as a copy
  source. Any kill that takes TC code license-checks the file and records
  attribution in `DECISIONS.md` + `THIRD_PARTY.md`.
- **No craft-libs git deps** enter Umber (the framework port is TC-internal).
- **No ArtCraft brand assets, trademarks, fonts, or textures** enter Umber.
- Blender (if referenced) stays behavior-only (GPL-2.0+).

## Method (unchanged)

Every candidate: source evidence → Umber current state (grounded in repo
greps dated 2026-12-30) → verdict.

- **ABSORB** — build it; queued into a wave; each kill follows
  brief → lock → RED → code → battery → review → report → origin verify.
- **PARITY-CHECK** — verify Umber's behavior against the candidate first;
  absorb only what is actually missing. Evidence before build.
- **ALREADY-HAVE** — Umber has it; evidence cited; no action.
- **N/A** — outside Umber's ratified scope (closed non-goals / permanent
  walls / platform scope).
- **DEFERRED-COLLISION** — touches an explicit STATE.md deferral.

## Candidate table — v0.7.4+ delta

### F. Robustness and recovery

| # | Candidate (TC source) | Umber state (grounded 2026-12-30) | Verdict |
|---|---|---|---|
| N1 | Recover individual autosave copies after an interrupted session; recovery dialog lists copies, open/discard each separately; record which project each copy came from; offer a newer copy when a saved project is opened (v0.7.4 `862c976c` `244bc25d` `f2a612a8` `e658fe5a` `b0cde1b5` `e9ffa9ab`) | `recovery.rs` has `recovery_dir`/`snapshot_dir`/`RecoveryMeta`(source_project+mesh+written_unix)/`write_meta`/`pending`/`discard` + `AutosaveGate`; `main.rs:4425 autosave_tick` writes ONE snapshot; `main.rs ~4460 recovery_prompt` offers Recover/Discard ONCE (C2-3). **Single-snapshot, not multi-copy.** Provenance already recorded. | PARITY-CHECK → ABSORB (Wave F): multi-copy listing + per-copy open/discard + newer-copy offer. Umber's snapshot_dir is singular; TC keeps a copy list. |
| N2 | Windows Ink: keep strokes active until the pen lifts; end retained contact on focus loss; keep active after focus returns same frame (v0.7.4 `ec9d0802` `af39b848` `5213d9c6` `dcbc4177`) | `crates/stylus/src/winink.rs` is **passive decode, not the live hook** (STATE.md: "the live Windows Ink hook and real-pen validation remain blocked on a Windows session"). Contact-retention is hook-lane behavior. | N/A until the WinInk hook lane lands (Windows-session gated). Architecture input to the B7 stylus lane; record, do not build. |
| N3 | macOS native menu bar from the menu catalog + packaged Dock icon (v0.7.4 `d9d4c708` `4924292b`) | Umber targets **Windows + Linux** (SPEC; STATE.md). No macOS target. | N/A (platform scope). |

### G. Import fidelity and formats

| # | Candidate (TC source) | Umber state (grounded 2026-12-30) | Verdict |
|---|---|---|---|
| N4 | glTF secondary UV sets: keep with their vertices, budget across instances, keep out of bake/export copies, report the layout count, report the reader limit, keep cages + stroke replay when only secondary UVs change, open with the working layout when extra sets exceed budget (`400effcc` `5d86d52f` `0f369d9c` `e7b6f31c` `ef2cdd37` `3abd3bfb` `80ca5c78` `d49089fb`) | `crates/umber-mesh/src/gltf.rs:268` reads **`read_tex_coords(0)` only**; secondary TEXCOORD sets are silently dropped. `MeshData.uvs` is a single set. No layout-count reporting. | **ABSORB (Wave G)** — real import-fidelity gap. Reader keeps/budgets/reports secondary sets; bake/export stay on layout 0; report the limit. Security/import-fidelity alignment. |
| N5 | USD import diagnostics: preserve warning timestamps + one summary per import, keep USD names in the project, show skipped scene content after mesh import/reload, keep mixed-UV diagnostics out of the USD notice (`de777c3b` `4249fae0` `993a05aa` `35fafe8e` `e667d519`) | Umber HAS USD readers: `crates/umber-mesh/src/usd.rs` + `usdc.rs` (import) and `umber-export/src/usd.rs` (export, `MAX_USDA_EXPORT_BYTES`). Diagnostic-summary/skipped-content behavior unverified. | PARITY-CHECK → ABSORB if short (small; Wave G tail). Evidence before build. |
| N6 | Open a project / create one from a mesh **in the background**; keep Cancel reachable + settings intact while loading; keep project state across background loads (`099cd852` `5ab8be87` `1bc9a946`) | W-B4 lazy-tile-load (`a6f3342f`) landed the OPEN-SPEED half (pending sidecar registry, materialize-on-first-touch). Non-blocking open (UI stays responsive, Cancel reachable) is a separate UX half. | PARITY-CHECK → ABSORB (Wave G; medium). W-B4 is the perf foundation; this is the responsiveness layer. |
| N7 | Dropped images open Import Resources; batch dropped image paths; preserve project ownership; announce newly queued files (`fa78aff1` `09cc7e8b` `535b434a` `3b33bf7a`) | `main.rs:3616 load_dropped_mesh` routes dropped MESH files; `spp_import.rs`/`psd_import.rs`/`mesh_map_import.rs` consume `dropped_files`. Dropped IMAGE → Import dialog routing unverified. | PARITY-CHECK → ABSORB if short (small; Wave F). |

### H. Paint, bake, and view UX

| # | Candidate (TC source) | Umber state (grounded 2026-12-30) | Verdict |
|---|---|---|---|
| N8 | Choose whether a vertical or horizontal drag zooms the viewport (`6d249b13`) | `camera.rs:183 orbit(delta_yaw, delta_pitch)` + zoom clamps (`:64-66`); `Preferences` has `nav`/`nav_wheel_invert` but **no zoom-axis choice**. | ABSORB (small; Wave F). Add `nav_zoom_axis` pref + honor in the drag handler. |
| N9 | Record mouse + keyboard alternate shortcuts in Settings; saved shortcuts take precedence over Clone defaults; platform shortcuts; default shortcuts limited to documented painting controls (`0ba06c84` `34d47e77` `80d63c88` `b9f27bb1` `8ab35f7f`) | `Preferences.keymap_overrides` (id-keyed v2) + `prop_keymap` (per-property Assign Shortcut) exist. A **global shortcut-recording Settings surface** (record an alternate, see runtime labels) is absent. | ABSORB (medium; Wave G). Builds on the existing keymap plumbing; the recording UI is the gap. |
| N10 | Shift-select texture sets to edit bake settings together; changing distance units preserves per-set values (`60356594` `f41167e6` `8201613b` `61286ec0`) | `project.rs:380` bake groups (R-D1 linked sets sharing ONE config); `bakes_panel.rs:1007 bake_sets`, `:723 ground_plane_max_distance`, `:1289` checked maps. **Multi-set edit + unit-conversion preservation absent.** | ABSORB (small-medium; Wave F). |
| N11 | Baking texture-set list: check / visibility / solo menus (#1148 `5abe3cf1`); bindable action to show/hide high-poly and cage (`c53370a0`) | `viewport.rs:898 set_show_cage` + `main.rs:6077` wire the cage toggle (a Bakes-panel checkbox, not a bindable action); no per-set check/visibility/solo menu in the bake list. | ABSORB (small-medium; Wave F). |
| N12 | `tool.lassoFill`: fill a freehand loop in one undo step (#1290 `78cf355e`) | `crates/umber-mesh/src/polygon_fill.rs` (Polygon = 2D UV lasso, even-odd) + `fill.rs:1201` lasso-gated fill masks; a fill layer with a lasso mask is one undoable add. | PARITY-CHECK → likely ALREADY-HAVE (fill-layer + polygon mask). Verify the one-undo-step + freehand-loop UX; absorb only the delta. |
| N13 | Levels tab: keep an invalid draft + hold the component switch, focus follows the picked colour view, Clamp applies in the pass it is made, pending Auto does not overwrite newer input bounds, release stale tabs + reuse histogram scratch (`b2b165c9` `352df087` `0fe0e338` `b2058567` `1d82ade2`) | Umber's Levels is a **graph op** (`graph_eval.rs:158 GpuOp::Levels`, `ENTRY_LEVELS`) + `curve.rs` shared editor + `mtlx.rs histogram_match` (auto-levels). TC's Levels is a dedicated tab with different semantics. | PARITY-CHECK (semantics differ). Note; absorb only a genuine Umber Levels-node gap. |
| N14 | Normal mixing: Respect Replace when packing/tracing normals + exporting the final map; CPU normal mixing without a GPU adapter; restore the selected blend mask on redo + require GPU when requested (`88b7c69c` `c29cfcf6` `5960adc7` `adf6e151`) | Umber has normal bake + the 32-mode blend census + byte-identical goldens. Replace-semantics-in-normal-packing + CPU-fallback are the C5 family (12-15 carry). | PARITY-CHECK (fold into C5 carry). |
| N15 | Material blend: blend two shelf materials with a paintable mask + export the same weight; both recipes over the same channel defaults; material-specific channels + restored export weights; cancel stale material overviews (`10013f74` `7f6172dd` `722f0341` `d9849aa2` `929925ac`) | Umber material layers keep per-channel blend (`main.rs:8879`); a layer stack with a mask IS a two-material blend. | PARITY-CHECK → likely ALREADY-HAVE shape. Verify export-weight parity; absorb only the delta. |
| N16 | Polygon Fill: fix shared-edge fill + tile-resize rollback; UV-mirror reach + cross-tile picking (`83be6d50` `0f259347`) | Umber has `polygon_fill.rs` + UDIM cross-tile stroke continuity (`0bb39011`) + seam graph. | PARITY-CHECK (small; these are TC bug-fix edges — verify Umber's equivalents hold). |
| N17 | Number fields end their edit on Enter; unavailable items/options look greyed (`2a887e85`) | `value_field.rs` handles Enter (test `:1050-1051` keys Enter up+down). Greyed-unavailable = the B10 toolbar-greying carry (12-15). | ALREADY-HAVE (Enter) / PARITY (greying → B10 carry). |
| N18 | Brush preset sheet: flat groups + scroll-to-save row; Orientation stamp keeps its own picture (no flicker); restore six jitter dabs + full generator names (`98d76843` `c00a31c3` `108049a0`) | Umber brush presets exist (`umber-brush/preset.rs`); shelf UI landed (U3). | PARITY-CHECK (small UX polish; absorb only a genuine gap). |
| N19 | Views: light brush outline + projection box; axis gizmo sized to its lines (`5c358a7b`) | W-A2 brush outline landed (`36a4c631`); axis gizmo landed (g1 `46e66ab`). Projection box unverified. | ALREADY-HAVE (outline, gizmo) / PARITY (projection box). |

### I. Performance and release engineering

| # | Candidate (TC source) | Umber state (grounded 2026-12-30) | Verdict |
|---|---|---|---|
| N20 | Export packed glTF occlusion/roughness/metallic maps faster using the GPU (`183352c4` `04264cea` `d06cd3fe`) | `umber-export/src/driver.rs` `gltf_metal_rough()` preset + `packed_channel()` = **CPU pack**. | ABSORB (Wave H; performance — design brief, rides the Wave D perf lane). |
| N21 | Packaging: per-user + machine-wide MSI; ArtCraft package repo from .deb/.rpm; postinst sync; CI actions.lock; SonarCloud; ACCESSIBILITY.md (`13a354e1` `d81788b0` `b9d93a47` `524b221a` `7665cd44` `7ab6ff43`) | Umber alpha = unsigned GitHub pre-release + SHA-256; CI = release gate + weekly; release TAG is partner-gated. | ABSORB as release-engineering design (the E5 carry): artifact-matrix + nightly-unsigned plan + a11y doc. Signing account + tag stay external/gated. |
| N22 | craft-libs framework port (mesh/UV/camera into the shared ecosystem) + revert storm (`60472387` and ~800 churn commits) | TC-internal architecture migration; Umber has its own 16-crate layout. | N/A (not absorbable surface; no product edge for Umber). |

## Carried from the 2026-12-15 program (open, NOT re-triaged)

These stay queued from `2026-12-15-texturecraft-blender-absorption.md`:

- **Parity batch tail** (dragon-side, lighter process): A1 snapshot sharing,
  A3 pipeline-reload cost, A8 fill composite, B6 grazing strokes, B10 toolbar
  greying, C2 live bake preview, C4 fitted cages, C5 normal bit-depth/bent/
  curvature, D4 retarget semantics, D6 `.umbersmart` vs MC v3, D7 ICC export,
  E1 agent discovery, E4 brush-save rollback.
- **Wave B** — import hardening (A7 decode caps/budgets + D8 glTF/OBJ edge).
- **Wave C** — device resilience (A5 wgpu device-lost hook → save → restart).
- **Wave D** — performance (A1 → A2 8K GPU layer caching → A3 pipeline reload).
- **Wave E** — product breadth (D1 PBR-folder import, D3 generator catalog,
  D2 channel presets, D5 export presets/formats, B8 seam-aware filters, B4
  per-brush settings, D4 changeMesh, C2/C3 bake preview + pre-bake checks,
  E5 release engineering, D6/D7 parity items).
- **B3** demoted to a design question (undoable app-settings semantics).
- **B7** pressure-keep + shared-tablet-adapter (stylus lane; N2 feeds it).

## Waves (landing order for the NEW delta)

- **Wave F — immediate small kills** (disjoint surfaces; each
  brief → lock → RED → code → battery → review → report):
  F1 zoom-axis pref (N8), F2 bake-set multi-select + unit preservation (N10),
  F3 bindable cage/high-poly toggle + bake-set list menu (N11), F4 dropped-
  image → Import routing (N7, parity first), F5 autosave multi-copy recovery
  (N1). Surfaces: `preferences.rs`+camera/viewport nav, `bakes_panel.rs`+
  `project.rs` bake groups, `viewport.rs` show_cage + actions, `main.rs` drop
  routing, `recovery.rs`+`main.rs` recovery_prompt.
- **Wave G — new medium kills**: G1 glTF secondary-UV fidelity (N4), G2 global
  shortcut-recording Settings (N9), G3 background project open (N6), G4 USD
  import diagnostics (N5, if the parity check shows a gap).
- **Wave H — new performance/breadth**: H1 GPU glTF ORM pack export (N20,
  design brief, rides Wave D), H2 release-engineering artifact matrix + a11y
  doc (N21, the E5 carry; tag stays partner-gated).
- **Carried waves B/C/D/E** land alongside as budget allows (the 12-15
  program's queue is unchanged and still valid).

## Execution notes

- Every absorb follows the working protocol: one cargo stack under
  `flock /tmp/umber-cargo.lock`, scoped kill-lock, brief, RED, implementation,
  dragon battery (rustfmt --check, check-layers.py, scorecard.py --check,
  clippy -D warnings, cargo test on changed crates), independent review,
  kill report, queue row, path-limited `dcommit`, `scripts/safe-push.py`,
  origin verify.
- New user-facing strings land in BOTH `assets/i18n/en-US.ftl` and
  `pt-BR.ftl` (parity checked; catalogs at 1356 / 1375 lines as of 2026-12-30).
- Any kill taking TC code license-checks the file and records attribution in
  `DECISIONS.md` + `THIRD_PARTY.md` (clean-room re-implementation records the
  TC PR/commit as idea evidence, not a copy source).
- The v0.1 campaign gates and the dogfood lane are unchanged; this program
  runs alongside them. Release tags/artifacts stay partner-gated.
- Parity-check and research items are dragon-side (lighter process: no claw
  ceremony, single batch commit, no battery); behavior-changing work keeps
  full ceremony. Do not downgrade a behavior-changing task to lighter process.

## Verdict corrections (2026-12-30, deep scoping after F1 landed)

Deeper repo scoping refined four candidates after F1. These corrections
supersede the surface-triage rows above.

- **F2 / N10 (bake-set multi-select + unit preservation) → ALREADY-HAVE /
  N-A. No kill.** Umber's batch bake edit already exists via R-D1 bake
  groups: `BakeGroupCarry` (`crates/umber-core/src/project.rs:380`) is a named
  set of texture sets sharing ONE `BakeSettingsBlock`, and `bakes_panel.rs`
  `settings_for`/`write_settings` route an edit to the group block so every
  member sees it. Preservation-on-switch already exists:
  `set_settings_focus` (bakes_panel.rs:1862) commits the old focus, loads the
  new set's stored block, and only adopts the current sliders for a set with
  no block yet. TC's unit/mode-preservation fixes have NO anchor in Umber:
  there is no bake-unit system (`ground_plane_max_distance` is a world-unit
  f32, bakes_panel.rs:723; no unit enum/switch) and a mode change does not
  reset output dimensions. Porting TC's BakeFields module would mean building
  a bake-unit feature Umber does not have: scope creep, not absorption.

- **F4 / N7 (dropped-image → Import Resources) → model mismatch; product
  decision, no forced kill.** Umber's drop routing is deliberately
  per-importer: `load_dropped_mesh` (main.rs:3646, filtered by
  `empty_state::is_mesh_file`, empty_state.rs:211, whose own test asserts
  `.png`/`.exr` are NOT meshes), plus `mesh_map_import.rs:696` (`.png` mesh
  maps), `psd_import.rs:1219`, `spp_import.rs:136`. There is no general
  "Import Resources" image queue to route an unmatched drop into: Umber's
  import surface is mesh-map/PSD/SPP sections, and image assets enter through
  typed lanes (stencil, brush `.stamp.png` sidecar, environment via `env.rs`,
  graph `image_asset` param). TC's unified drop→import window is an
  architectural difference, not missing wiring. A "drop any image → asset
  queue" kill would build a general image-import feature. Surfaced to Bessa
  as a product decision.

- **F5 / N1 (autosave multi-copy recovery) → real gap but a PRODUCT
  DECISION.** Umber has a clean, audited single-snapshot recovery (C2-3):
  `recovery.rs` `snapshot_dir`/`RecoveryMeta` (source_project + mesh +
  written_unix provenance already recorded)/`pending`/`discard` + the
  ask-once `recovery_prompt`. TC's multi-copy list + per-copy open/discard +
  newer-copy offer is a genuine robustness feature but changes established
  audited behaviour (single-snapshot ask-once). How much crash-safety history
  Umber keeps is a product choice, not pure absorption. Surfaced for Bessa's
  ruling before building.

- **G1 / N4 (glTF secondary-UV fidelity) → real gap, clean anchor, bounded
  additive kill. Design brief issued (next kill):**
  `docs/loop/briefs/2026-12-30-g1-gltf-secondary-uv.md`. Confirmed:
  `gltf.rs:268` reads `read_tex_coords(0)` only; secondary TEXCOORD sets are
  silently dropped (real data loss for game-ready multi-UV assets). The fix
  follows the proven `triangle_materials` precedent (`MeshData` derives
  `Default`, lib.rs:67; that field's doc states literals use
  `..Default::default()` to stay valid): add `#[serde(default)] secondary_uvs`,
  the glTF reader fills it, bake/export stay on layout 0, report the layout
  count. Ripple is mechanical: verify the 42 `MeshData {` sites (30 files) use
  the Default spread. Low-stakes (additive, not irreversible).

**Net:** wave F shrinks honestly. F1 landed; F2/F4 close as ALREADY-HAVE /
N-A with evidence (no forced kills); F5 is a product decision (Bessa); G1 is
the next briefed pure-absorption kill. Waves G/H otherwise stand (G2 shortcut
recording, G3 background open, H1 GPU ORM export, H2 release engineering).
