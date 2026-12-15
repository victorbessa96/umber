# Absorption parity batch 1 (2026-12-15)

Method: dragon-side evidence battery (grep anchors against the repo at
`6fa17300`), under Bessa's 2026-12-15 lighter-process directive: self-review,
single batch commit, no claw ceremony for research notes. Per the absorption
brief, each PARITY-CHECK item gets a verdict; only genuinely-missing items
become ABSORB kills.

Verdict classes: **ALREADY-HAVE** / **PARTIAL** / **ABSORB-candidate** /
**DIVERGENT** (deliberate design difference) / **DEFERRED-RUNTIME** (needs a
runtime or golden check, not a grep).

## Verdicts

1. **A1 region-limited undo/redo, snapshot sharing — ALREADY-HAVE.** The
   journal is per-tile region-scoped by construction: `record_paint_capture`
   (paint_state.rs:4973+) stores/restores per-tile dirty rects only; census
   proved the 64-entry/256 MiB envelope + per-tile sidecars. "Sharing
   unchanged tile planes" is inherent (untouched regions are never stored).
   GPU-tile snapshot pool hooks exist for the future (undo.rs:29, :62, :286).
   Fill recomposite parity = A8's cache below.
2. **A4 large-project load streaming — PARTIAL/UNVERIFIED.** The per-tile
   sidecar layout (persistence.rs:24-44, channel-aware `paint_tile_path`)
   makes streaming trivially possible; whether the app-side loader
   (document.rs `load_project`/`open_project`) reads every sidecar eagerly is
   unverified. First question for the runtime sub-batch; if eager → ABSORB
   (bounded: lazy per-tile load + shared payload reads).
3. **A8 fill recomposite speed — ALREADY-HAVE.** `fill_uniform` cache
   (graph_eval.rs:2151) + idmask prewarm so the first click hits a warm cache
   (paint_state.rs:11880-11887); census recorded fill-cache-lifecycle parity
   landed `8747c681`. TC's 1.6-2.2x figure is their engine's delta.
4. **B5 color sampling — PARTIAL.** Single-click eyedropper is fully wired
   (status_bar.rs:132 armed state; main.rs:1273 pick overrides preset color;
   :2205 linearize-on-import; brush_panel.rs:199/:238 strip semantics +
   pick-survives-preset). Missing: drag-accumulate blending picks (Blender
   5.1 7178bae1d1) → ABSORB-candidate (small). Corner-domain attribute-
   accurate sampling: unverified (sampling code check, sub-batch).
5. **B6 steep-angle stroke coverage — DIVERGENT (design choice, not a gap).**
   Umber deliberately weakens grazing faces: front-face falloff
   (viewport.rs:3944 test "front_face_falloff_weakens_a_grazing_face_and_
   spares_head_on"), a stroke grazing-fade toggle off by default
   (brush_panel.rs:1804), silhouette kept at dot==0 (projection.rs:796). TC
   #442 paints steep-angle faces fully. No kill unless Bessa wants TC
   semantics; a golden stroke on a curved surface is the runtime check if he
   does.
6. **B9 mask fill with image source — ABSORB-candidate (small-medium).** No
   image-source mask fill exists (only the synthetic gray rect fill in
   retouch.rs:1593). TC #373.
7. **B10 greyed tools that can't act — PARTIAL ALREADY-HAVE.** `command.list`
   exposes live `disabled_reason` (verified live 2026-12-15), a greyed Bake
   button exists (actions.rs:1085), per-map enable/disable in bakes
   (bakes_panel.rs:2128-2156). Full toolbar greying against selection
   semantics = small gap, low value while disabled_reason is live.
8. **C2 live bake preview — PARTIAL/DEFERRED-RUNTIME.** A viewport-preview
   mechanism for bake maps exists (bakes_panel.rs:188 — MeshMapKind feeds the
   viewport preview); live preview during a running bake is unverified; the
   sub-512 preview sizes left with an earlier switch (bakes_panel.rs:169).
   Runtime check in the sub-batch.
9. **C4 fitted cages — PARTIAL ALREADY-HAVE.** Cage controls (umber-bake
   lib.rs:4), per-vertex cage offsets uploaded padded (transfer.rs:28, :351),
   auto-cage D2 landed (census), a reserved binding for future cage/mirror
   transfer (opacity.rs:412). "Fitted vs auto" is a UI-semantics question,
   small.
10. **C5 normals >8bit / bent / curvature-at-size — PARTIAL + DEFERRED-
    RUNTIME.** Bent normals exist on the mesh-fed path (ao.rs:100-115,
    `with_bent_normals`; the parameter-plane path has no bent output);
    curvature bakes exist (lib.rs:4). 16-bit normals in the viewport (TC
    #437) and curvature at every bake size (TC #537) need golden-backed
    runtime verification.
11. **C6 bake mode pass — ABSORB-candidate (small-medium).** No BakeMode /
    baking-visualization / neutral-material pass found (the "neutral" hits
    are AO edge-clamp in skew.rs, unrelated). TC #413.
12. **D4 move project onto another mesh — ABSORB-candidate (small-medium).**
    `retarget_set` is a session-set rename only (mesh_import:473-475);
    `mesh.load` swaps meshes with no UV/paint migration. TC #230
    `file.changeMesh`. Alternative: record N-A if per-mesh projects are the
    intended design — that is a Bessa ruling, not a grep.
13. **D6 portable materials / MC v3 packages — ALREADY-HAVE class.**
    `.umbersmart` material packages exist (document.rs, main.rs,
    umber-cli/agent.rs, import_asset.rs). MaterialCraft v3 is a competitor-
    specific format; parity awareness only, nothing to absorb.
14. **D7 shared ICC v2 export profiles — ALREADY-HAVE.** `embed_srgb_iccp`
    runs on the PNG export path (export driver.rs:945) with a pinned test
    (driver.rs:991-997: color-managed PNG8 carries the iCCP chunk data maps
    do not). One small check remains: the ICC profile version header for the
    "v2" claim.
15. **E1 agents into an open window — ABSORB-candidate (small UX) with a
    security note.** No open-window discovery exists (discovery/advertise/
    mdns greps clean); the auth-first token channel is deliberate. TC #1008's
    UX (agent connects without special flags, MCP setup documented) can be
    absorbed WITHOUT weakening auth-first: a project-dir lockfile or
    `umber-cli connect` discovery that carries the port + token-FILE PATH
    (never the token value). If Bessa prefers status quo → N-A.
16. **E4 brush-save rollback reporting — PARTIAL/UNVERIFIED.** The brush
    library exists (assets_panel.rs over `umber_brush::preset_library::
    Library`); whether the save path does rollback + cleanup + reported
    failure (TC #1013) is unverified. Small ABSORB-candidate pending the
    save-path check.
17. **E6 CLI flags + bundle — PARTIAL.** The CLI has real subcommands with
    flags (`bench [--size N] [--rays N] [--json PATH]`, agent + import_asset
    modules); `--in-place`, global `--json`/preference flags, and shipping in
    the app bundle are unverified. Small ABSORB-candidate (UX).

## Disposition summary

- **ALREADY-HAVE (4):** A1, A8, D6, D7 (D7 keeps a one-line version-header
  check).
- **ABSORB-candidates for follow-up kills (7, rough size order):** B9 mask
  fill image source (s-m); C6 bake mode (s-m); D4 mesh-retarget migration
  (s-m, or N-A by ruling); E1 auth-first-preserving discovery (s); E4 brush
  save reporting (s, pending check); B5 drag-accumulate picks (s); E6 CLI
  flags/bundle (s); plus A4 lazy load if the loader proves eager.
- **DIVERGENT (1):** B6 — Bessa's call whether Umber adopts TC's full
  steep-angle coverage over the current falloff philosophy.
- **DEFERRED-RUNTIME sub-batch (6 questions):** A4 loader eagerness; C2 live
  bake preview; C5 16-bit normals + curvature-at-size goldens; B5
  corner-domain sampling; E4 brush-save path; D7 ICC version header.

No behavior changed in this batch: it is evidence only. The ABSORB list feeds
Wave B+ dispatches; each candidate becomes its own brief with the usual lock/
review/battery rigor (behavior-changing work keeps full ceremony per the
lighter-process directive's own carve-out).

## Sub-batch answers (2026-12-15, same day, run in parallel with the W-B2 claw)

- **D7 CLOSED**: the bundled profile is a pinned inline constant
  (`SRGB_ICC_PROFILE`, icc.rs:15, 2576 bytes, `acsp` at bytes 36-40 asserted
  by the test at :237-238, sourced from the system color-sync sRGB profile).
  The one remaining gap: the ICC version header (bytes 8-11) is not
  asserted — a one-line test extension closes the "v2" claim.
  ALREADY-HAVE confirmed.
- **B5 REFINED**: the pick gesture is CPU-sampled at the pointer while held,
  with per-tile readback caching and symmetry-aware mirrored-row sampling
  (uv_view.rs:81-89, :598, :620). Drag-accumulate blending (Blender
  7178bae1d1) is still missing → ABSORB-candidate (small); corner-domain
  attribute-accurate sampling folds into the same candidate as a minor
  accuracy question.
- **C2 REFINED**: post-bake results feed the viewport preview
  (bakes_panel.rs:188, MeshMapKind), bake state is tracked (`is_baking()`
  :2485), failures report instead of sticking "still baking" forever (:1266),
  auto-rebake exists (:2418). A mid-bake live/progressive preview is absent
  → small ABSORB-candidate, or N-A if headless batch-bake semantics are the
  intended design (Bessa's call, same shape as B6).
- **E4 N-A-LEAN**: no production brush-save path exists — the library is
  load-side (`load_from_dirs`; broken files land in `errors`, shelf survives,
  test-proven) and `write_preset` (preset_library.rs:297) is a test helper.
  TC #1013 has nothing to fix on the current surface; revisit if a
  user-brush save feature ever lands.
- **A4 CLOSED (supersedes the same-day deferral — the trace area never
  overlapped the claw's edits)**: the loader IS eager. `open_project_at`
  (main.rs:4823) runs `load_paint_tiles_reported` (persistence.rs:1383)
  synchronously at open for EVERY set — "planes of parked sets load too" —
  plus `load_quick_masks` (:1961) in the same pass. That is precisely TC
  #994/#519's pain (slow large-project opens; streaming tile payloads).
  → **ABSORB-candidate confirmed (bounded)**: lazy per-tile decode + shared
  streaming payload reads, keeping the no-stale-pixel-state invariants
  (parked-set planes, mask pruning against live ids). The engine already
  materializes planes on first touch (record_paint_capture docs) — the
  natural lazy seam exists. Kill name when dispatched: W-B4 (B3 reserved
  for the B9 mask-fill brief).
- **C5 UNCHANGED**: DEFERRED-RUNTIME (16-bit normals + curvature-at-size
  goldens).