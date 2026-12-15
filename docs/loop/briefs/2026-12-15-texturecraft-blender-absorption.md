# Absorption brief — TextureCraft v0.6.0–v0.7.3 + Blender 5.1–5.3 → Umber

Date: 2026-12-15. Author: Razul. Commissioned by Bessa (2026-12-15, restated
three times): "absorb all of the updates and upgrades texturecraft got over
this month, and check Blender as well. Absorb everything that's an improvement
and an advantage into our Umber project."

## Sources (evidence, fetched 2026-12-15)

- `storytold/texturecraft` GitHub releases: v0.6.0 (2026-11-11), v0.6.1
  (2026-11-12), v0.7.0 (2026-12-06), v0.7.1 (2026-12-07), v0.7.2 (2026-12-08),
  v0.7.3 (2026-12-10), nightlies through 2026-12-13. "This month" = the
  December wave (v0.7.0–0.7.3); the November wave is included as context
  because v0.7.0's changelog spans it.
- `midasmatterhorn/artcraft-skills` v2.2.0 (2026-12-10): TextureCraft
  0.6.1→0.7.3 summary — multi-channel sets 21→72 channels (21 shaded),
  generator catalogue 7→16, Asset and Bake Mode passes, fitted cages,
  bake-settings sync and log, live bake preview, auto-rebake, PBR-folder
  import, MaterialCraft v3 packages; commands 177→251, filters 31→47, export
  presets 10→17, formats 8→11, MCP tools 22→23; CLI ships in the app with
  `--in-place`, `--json`, and global preference flags.
- Blender 5.3 release notes (released 2026-11-10), Sculpt/Paint/Texture
  section and changelog; Blender 5.1 (2026-03-17) and 5.2 as context for
  paint-UX items that persist into 5.3.
- Umber ground truth: `STATE.md` (spine 2026-11-28), live repo greps
  (2026-12-15), census `docs/loop/kill-reports/2026-11-30-v0-1-acceptance-census.md`,
  work map `docs/loop/next-steps-2026-11-30.md`.

## Legal posture

- TextureCraft is **MIT OR Apache-2.0** (repo license badge, fetched
  2026-12-15). Permissive: code-level absorption is legally viable with
  attribution, and Umber (GPL-3.0) may accept MIT/Apache code (one-way
  compatible). Default posture remains **clean-room behavior absorption**:
  re-implement against Umber's architecture (the crate layouts differ; TC
  carries a craft-libs shared ecosystem), cite TC PR numbers as idea evidence,
  never as a copy source. Any kill that does take TC code license-checks the
  file and records attribution in `DECISIONS.md`.
- Blender is GPL-2.0+: **behavior only**, no code. Release notes are idea
  evidence.
- No third-party assets, textures, models, or ArtCraft trademarks enter Umber.

## Method

Every candidate: source evidence → Umber current state (grounded in repo
greps / STATE / census, dated 2026-12-15) → verdict.

- **ABSORB** — build it; queued into a wave; each kill follows brief → lock →
  RED → code → battery → review → report → origin verification.
- **PARITY-CHECK** — verify Umber's behavior against the candidate first;
  absorb only what is actually missing. Evidence before build.
- **ALREADY-HAVE** — Umber has it; evidence cited; no action.
- **N/A** — outside Umber's ratified scope (closed non-goals / permanent
  walls).
- **DEFERRED-COLLISION** — touches an explicit STATE.md deferral; stays
  deferred unless Bessa says otherwise.

## Candidate table

### A. Performance and robustness

| # | Candidate (source) | Umber state (grounded 2026-12-15) | Verdict |
|---|---|---|---|
| A1 | Region-limited undo/redo + fill recomposites for high-res/UDIM; undo snapshots share unchanged tile planes (Blender 5.3 #162768; TC #228 #225 #477 #480) | dirty-rect journal + 64-entry/256 MiB envelope + tile sidecars (census); snapshot structural sharing unverified | PARITY-CHECK → ABSORB if short |
| A2 | GPU layer caching for 8K painting/masking/filter edits; full-resolution preview fixes (TC #1002) | no 8K target or cap found (grep `8192`/`MAX_TILE`/`MAX_TARGET`); CPU conditioning → GPU splat | ABSORB (Wave D; design brief required) |
| A3 | Background shader preparation; GPU filter-pipeline reload ~200x faster (TC #1004) | wgpu pipelines built on demand; filter suite partial (`retouch.rs`) | PARITY-CHECK (reload cost) → ABSORB with filter growth |
| A4 | Large projects open ~8x faster; shared streaming project tile payloads (TC #994 #519) | load path in `umber-paint/persistence.rs` + document; strategy unverified | PARITY-CHECK → ABSORB (lazy/streaming load) |
| A5 | Small-heap Vulkan resilience: heap-budget rejection fallback, driver-reset save-and-restart, seam-padded GPU compositing (TC #1040 #1035 #1038) | NO device-loss handling found (grep: `tombstone` hits are layer tombstones only) | ABSORB (Wave C; wgpu device-lost hook → state save → restart). High value: robustness identity + security/architecture posture |
| A6 | GPU cache usage shown in the status bar (TC #996) | status bar exists; no cache meter | ABSORB (small) |
| A7 | Import decode caps and budgets: 64-Mtexel decode cap, payload budgets, bounded USD/PLY/FBX/OBJ readers, ZIP64 entry guard, atomic-write symlink defense, FBX instance control-point bounds, Alembic 255-entry cap, hex-color validation, COLLADA entity decode (TC #506 #499 #531-534 #466 #464 #502 #339 #336 #503) | SVG path has typed budgets (K-wave); mesh-importer caps unverified | ABSORB (Wave B; security-architecture alignment — decoder DoS surface) |
| A8 | Procedural fills composite 1.6–2.2x faster (TC #204) | fill cache-lifecycle parity landed `8747c681` (census) | PARITY-CHECK (likely ALREADY-HAVE class) |

### B. Paint and tools

| # | Candidate (source) | Umber state (grounded 2026-12-15) | Verdict |
|---|---|---|---|
| B1 | Live brush outline under the pointer in the 2D view while painting (TC #220) | brush-panel thumbnails only (`asset_thumbs.rs brush_preview`); no in-canvas outline found | ABSORB (small; high perceived quality) |
| B2 | Esc cancels an in-progress stroke (Blender 5.1 746c83811b) | Esc bound to flyout/graph/selection only; no stroke-cancel found | ABSORB (small) |
| B3 | Property changes while painting create undo steps (Blender 5.1 0ac5946a89) | journal covers strokes/layer ops/graph commands; brush-property changes not covered | ABSORB (small-medium) |
| B4 | Per-brush settings: size/strength/color toggles stored per brush, scene-level opt-in (Blender 5.3 6ecfe4e810) | single global brush + presets (`umber-brush/preset.rs`) | ABSORB (medium) |
| B5 | Color sampling: drag-accumulate blending picks; attribute-accurate corner-domain sampling (Blender 5.1 43cf72f1b8 7178bae1d1) | eyedropper exists | PARITY-CHECK → ABSORB if short (small) |
| B6 | Paint the whole stroke on surfaces seen at a steep angle (TC #442) | dab spacing/conditioning landed; grazing-angle coverage unverified | PARITY-CHECK (golden stroke on curved surface) → ABSORB if short |
| B7 | Pen pressure retained across frames without touch updates (TC #399); shared tablet adapter reads pressure on X11/Wayland/macOS (TC #1044) | XI2 Linux live; WinInk/Wintab B1/B2 open; touch fallback | ABSORB (pressure-keep = small fix now; shared adapter = architecture input to B1/B2 design) |
| B8 | Seam-aware filters: slope blur, warp, directional blur continuing across UV seams (TC #688) | seam-aware stamping + UDIM stroke continuity `0bb39011` landed; retouch suite partial | ABSORB (Wave E; design brief required) |
| B9 | Mask Fill effects can take an image source (TC #373); anchor points in masks + generator micro-detail (TC #395) | masks + quick mask landed; mask-fill image source unverified | PARITY-CHECK → ABSORB |
| B10 | Tool availability: grey tools that can't act on the selection (TC #410) | `command.list` exposes live `disabled_reason` (verified live 2026-12-15); toolbar greying unverified | PARITY-CHECK (likely partial ALREADY-HAVE) |

### C. Bake

| # | Candidate (source) | Umber state (grounded 2026-12-15) | Verdict |
|---|---|---|---|
| C1 | Auto-rebake on parameter change + bake log + settings sync (TC #413 family; artcraft summary) | ALREADY-HAVE — §6:58 auto-rebake (500 ms gate after last change, default off), bake log, skew correction (`bakes_panel.rs:52-139`) | ALREADY-HAVE |
| C2 | Live bake preview (artcraft summary) | Display tab exists; live bake preview unverified | PARITY-CHECK → ABSORB if short |
| C3 | Pre-bake checks: settings validation before a long bake (TC #413) | none found | ABSORB (small-medium; QA value — catches bad cage/source before long bakes) |
| C4 | Fitted cages (artcraft summary) | auto-cage D2 landed | PARITY-CHECK (fit vs auto semantics) |
| C5 | Baked normals above 8 bits in the viewport (TC #437); bent normals bake in tangent space (TC #542); curvature + edge wear even on rounded surfaces at every bake size (TC #537) | bake goldens exist; these specific behaviors unverified | PARITY-CHECK (golden-backed) → ABSORB if short |
| C6 | Bake Mode pass: baking visualization, neutral material (TC #413) | Bakes tab exists; visualization/neutral material unverified | PARITY-CHECK |

### D. Assets, layers, formats

| # | Candidate (source) | Umber state (grounded 2026-12-15) | Verdict |
|---|---|---|---|
| D1 | Import a folder/files/zip of PBR textures as one fill layer (TC #263) | Assets tab + fill layers exist; folder import unverified | ABSORB (medium; real workflow value) |
| D2 | Multi-channel set breadth: 21→72 channels, 21 shaded (artcraft summary) | 5 built-ins + custom channels + per-channel sizing (UI verified 2026-12-15); architecture at parity, breadth = catalog work | ABSORB as channel preset catalog (Wave E) |
| D3 | Generator catalogue 7→16 + generator panel: global adjustments, output resolution, image inputs (TC #408); mesh-map generator offset sliders (TC #231) | node-graph procedural generation exists (noise/pattern/gradient/synth/spatial nodes); catalogue UX absent | ABSORB (generator preset catalog over the graph; Wave E; design brief required) |
| D4 | `file.changeMesh`: move a project onto another mesh (TC #230); Project Configuration window (TC #525) | `mesh.load` swaps meshes; retarget semantics (UV/paint migration) unverified | PARITY-CHECK → ABSORB (small-medium) |
| D5 | Export presets 10→17, formats 8→11 (artcraft summary) | 4 presets + PNG/EXR/glTF-ORM (SPEC; census PROVEN) | ABSORB (breadth; each preset needs goldens; Wave E) |
| D6 | Portable materials + SBS link preservation; MaterialCraft v3 packages (TC #516; artcraft summary) | OpenPBR/MaterialX viewport + OCIO + `.umbersmart` material layers (UI verified) | PARITY-CHECK (`.umbersmart` vs MC v3 package semantics) |
| D7 | Shared ICC v2 serialization for exported colour profiles (TC #529) | OCIO 2.5 real mode; ICC embedding on export unverified | PARITY-CHECK → ABSORB if short (small) |
| D8 | glTF scenes without a nodes array import (TC #457); OBJ/glTF parsed without copying whole inputs (TC #503) | importer suites green (census); edge behaviors unverified | fold into Wave B hardening |

### E. Agent, CLI, release engineering

| # | Candidate (source) | Umber state (grounded 2026-12-15) | Verdict |
|---|---|---|---|
| E1 | Agents in the open window without a special flag; MCP setup documented with the CLI (TC #1008) | auth-first control channel + bridge (21 tools) + `umber-cli`; open-window auto-discovery unverified | PARITY-CHECK → ABSORB (agent-connect UX) |
| E2 | Control token redacted in Debug output (TC #1011) | `ControlServer.token` is a `pub String` (`control.rs:147-153`); Debug-derive leak surface unverified | ABSORB (small security hardening — Umber home turf) |
| E3 | Log RPC errors instead of dropping them (TC #1012) | control-channel error handling unverified | ABSORB (small) |
| E4 | Report failed rollback + cleanup when saving a user brush (TC #1013) | brush-save error reporting unverified | PARITY-CHECK → ABSORB (small) |
| E5 | Signed release chain: `release-signing-key.asc` + `SHA256SUMS.txt.asc`, nightly-unsigned plan with signed wrappers, artifact matrix (deb/rpm/AppImage/Flatpak/OCI/pkg incl. aarch64 + FreeBSD) (TC release infra, fetched 2026-12-15) | alpha deliberately unsigned with SHA-256 (STATE); signing = D5 external gate | ABSORB (release engineering: nightly-unsigned plan + artifact matrix; signing account stays external — D5 unchanged) |
| E6 | CLI `--in-place`, `--json`, global preference flags; CLI ships in the app bundle (artcraft summary) | CLI exists; flag surface unverified | PARITY-CHECK → ABSORB (small UX) |
| E7 | Dependabot for Actions deps; CI local-profile speedups; style guidelines; optimization playbook (TC #448 #453 #509 #1021) | CI = release gate + weekly; hygiene is repo-internal | note only (no product surface; adopt where useful during Waves B/D) |

## N/A — closed scope and permanent walls (no action)

- Multiresolution texture/attribute display (Blender 5.3): Umber has no
  multires sculpt; mesh modeling/sculpting is a closed non-goal.
- Vertex/Weight Paint automasking + weight-brush defaults (Blender 5.3): no
  vertex/weight paint in Umber.
- Sculpt-mode items (Blur brush, mask toggles, cube-tip rounded cursor, brush
  curves, Transform Only Pivot): sculpting is a closed non-goal.
- Grease Pencil fill/hole workflow (Blender 5.1/5.3): N/A.
- 3D Texture Paint Brush (Blender 5.2+ roadmap, in progress): watch item —
  it confirms the direction; no Umber action.
- eframe/wgpu upgrade lanes (WASM shaders, tessellation, HDR surface, ray
  query): DEFERRED-COLLISION — explicit STATE.md deferrals; do not reopen
  without Bessa's word.
- `.spp` writing, `.sbsar` execution: permanent walls.
- AI inference: deferred (E1 is an automation surface, not inference —
  unaffected).

## Umber advantages already held (no action; balance)

- Editable vector/SVG import-export wave (K1–K8i): TC has no vector path.
- UDIM seam graph + seam-aware stamping + cross-tile stroke continuity
  (`0bb39011`): TC is converging (seam-padded GPU compositing #1040) but
  Umber's seam graph is deeper.
- 32-mode blend census + byte-identical goldens + dirty-rect undo journal
  with exact-byte and cap soak tests.
- OpenPBR-vs-MaterialX reference-renderer program + OCIO 2.5 real mode.
- WASM sandboxed plugin components with fuel/memory limits (TC's browser
  build is an app port, not a plugin sandbox).
- Auth-first token control protocol with dialog-blocking discipline
  (`command.run` refuses native dialogs over control).
- pt-BR localization with a native-speaker packet process.

## Waves (landing order)

- **Wave A — immediate small kills** (each: brief → lock → RED → code →
  battery → review → report): B1 brush outline, B2 Esc stroke-cancel, E2
  token redaction, E3 RPC-error logging, A6 GPU-cache status line, B3
  property-change undo (if journal extension is cheap). Disjoint surfaces:
  uv_view/viewport painting, stroke input handling, `control.rs`, app status
  bar, undo journal.
- **Wave B — import hardening** (A7 + D8): decode caps/budgets across mesh
  and asset importers; security-architecture alignment; golden-backed
  malformed-input refusals.
- **Wave C — device resilience** (A5): wgpu device-lost hook, small-heap
  fallback, driver-reset save-and-restart, seam-padded GPU compositing
  parity check.
- **Wave D — performance** (A1 parity → A4 streaming load → A2 8K GPU layer
  caching → A3 pipeline reload): A2 needs a design brief; the largest kill of
  this program.
- **Wave E — product breadth, v0.2** (D1 PBR-folder import, D3 generator
  catalog, D2 channel presets, D5 export presets/formats, B8 seam-aware
  filters, B4 per-brush settings, D4 changeMesh + configuration window,
  C2/C3 bake preview + pre-bake checks, E5 release engineering, D6/D7
  parity items).
- **Stylus-lane merge**: B7 pressure-keep rides the WinInk/Wintab B1/B2
  design; the shared-tablet-adapter idea becomes architecture input.

## Parity-check batch (run first; evidence before build)

A1 snapshot sharing, A3 reload cost, A4 load strategy, A8 fill composite,
B5 sampling, B6 grazing strokes, B9 mask-fill source, B10 toolbar greying,
C2 live bake preview, C4 fitted cages, C5 normal bit depth/bent/curvature,
C6 bake visualization, D4 retarget semantics, D6 `.umbersmart` vs MC v3,
D7 ICC export, E1 agent discovery, E4 brush-save rollback, E6 CLI flags.
Each check produces a short dated note; only what is genuinely missing gets
an ABSORB kill.

## Wave A execution notes (2026-12-15)

- **W-A1 dispatched** (opencode, deepseek-v4.1-flash-free, lock
  `razul-control-hardening`): E2+E3 combined into one control-channel
  hardening kill — brief `docs/loop/briefs/2026-12-15-control-hardening.md`
  (commit `1a072822`). Grounded anchors: `BridgeControl` derives Debug with
  `pub token: String` (control.rs:569-575), embedded in `BridgeState`;
  `BridgeServer` (556) and `BridgeState` (600) carry no Debug derive;
  control.rs has ~36 `let _ =` sites and ZERO tracing usage today.
- **W-A2 dispatched** (lock `razul-wave-a2`): B1 brush outline in the 2D UV
  view — brief `docs/loop/briefs/2026-12-15-uv-brush-outline.md`. Grounded:
  the 3D viewport already has the proven cursor (`brush_cursor.rs` public
  API + `viewport.rs:2002-2065` exemplar); `UvView::ui()` already receives
  `paint`; uv_view.rs tracks hover but draws no ring.
- **B3 verdict — DEMOTED to design question, not a wave-A kill.** Blender's
  "property changes create undo steps" assumes paint-mode properties are
  document-adjacent; Umber's brush settings are app-state presets
  (`BrushPreset`, preset.rs:307, size at 338) and the journal covers
  strokes/layer-ops/graph-commits only. Making app settings undoable is a
  semantics decision (what belongs in the document journal), not a small
  kill. Parked until a design note resolves it; do not dispatch as-is.
- **A6 scoped for a later batch:** the GPU-cache analogue is
  `PipelineCache` (graph_eval.rs:351-368, keyed by entry-point name) plus
  whatever texture/tile memory is cheaply tracked; the status bar is
  `status_bar.rs` + `StatusSnapshot` (main.rs:6074). Needs its own brief.
  SUPERSEDED: A6 executed as W-A3 the same day (resident plane bytes chosen
  over the pipeline-cache count by design ruling; the count stays deferred
  in the status_bar module docs).
- **Wave A LANDED 2026-12-15** (battery green at final state; all three
  review seats SHIP): W-A1 `e4c93564`, W-A2 `36a4c631`, W-A3 `cd5cb2bc`.
  Review lanes: flint-v1.1-free (W-A2, different-family MET); combined
  deepseek seat (W-A1+W-A3, same-family by NIM-lane 503 saturation,
  compensated by the source-verified evidence rule). Dragon fix round
  applied pre-landing: E0382 clone, clone_on_copy, log_clip cap, gating-
  keying assertion, stale comment, report anchor note. Owed follow-ups:
  Pick/IdMask main.rs wiring (W-A2), pt-BR native-speaker verdict (W-A3
  key), stale comments at main.rs:1176 + paint_state.rs:405 (W-A3
  disclosure). Next: parity-check batch, then Wave B (import hardening).

## Execution notes

- The v0.1 campaign gates are unchanged: this program runs alongside the
  completion campaign. Wave D performance work may absorb census C1/C2
  measurement; Wave B hardening may absorb census import rows.
- The dogfood lane (Task 2.1/2.2) is paused mid-debug 2026-12-15; state is
  preserved in task-progress `umber`; its lock was released and will be
  re-acquired on resume.
- Every absorb follows the working protocol: one cargo stack under flock,
  scoped kill lock, brief, independent verification, kill report,
  path-limited commit, `scripts/safe-push.py`. Public tags/releases remain
  gated by the release checklist and Bessa's release decision.