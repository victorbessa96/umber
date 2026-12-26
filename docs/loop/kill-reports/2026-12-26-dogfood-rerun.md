# Umber v0.1 dogfood RERUN at e428d668 (2026-12-26)

Task 2.1/2.2 re-execution of the two-material autonomous dogfood journey against the
current integration candidate, after the 2026-12-15 run was paused mid-debug. This is
an evidence re-run + disposition of the two open findings, not a new product kill.

## Candidate

| Field | Value |
|---|---|
| HEAD | `e428d668` (docs(e6) parity; tree clean at start, no sibling cargo, locks empty) |
| Binary | `target/debug/umber` sha256 `a91a2d48ac3435e3…` (built fresh under `/tmp/umber-cargo.lock`, 2m19s) |
| Fixture | `cube_2mat_ascii7400.fbx` sha256 `a952aebfbd3fb9ae…` (Body=1001, Hilt=1002) |
| Display | Xvfb `:97` 1920x1080x24, **no window manager**, Intel HD Graphics 530 (SKL GT2), Mesa 26.3.2 (Vulkan+GL) |
| Evidence root | `~/.hermes/state/umber-dogfood/e428d668-rerun/` (outside git, per plan:137) |
| Driver | `dogfood_driver_v2.py` (v1 with dynamic candidate stamping + W-B4-tolerant sidecar glob) |

25 commits ahead of the 12-15 candidate (`1508c127`, built from `4cbf8667`): W-A1/A2/A3
(control hardening, brush outline, status bar), W-B2 (cancel-stroke), W-B3 (mask fill),
W-B4 (lazy tile load), B5/C6/E6 parity docs.

## Step table (Task 2.2 journey)

| # | Step | Verdict | Evidence |
|---|------|---------|----------|
| 1 | Fresh launch | PASS | empty project mesh=None layers=0; j01-fresh.png 1296x729 |
| 2 | Mesh import + sets | PASS | vertices=36, tile_sets {1001:Body, 1002:Hilt}, multi_tile=True, seam=True |
| 3 | Viewport toggles | PASS | wireframe + grid toggled; j03/j04 shots |
| 4 | Fill + paint | **FAIL** | sidecar tile-1001.png 4096x4096 (and 1024x1024 when pinned) **all-transparent (0,0,0,0)**, distinct_colors=1; sha `16714dfd…` identical to the 12-15 run |
| 5 | Undo/redo | PASS | undo then redo executed; dirty_after_undo=False |
| 6 | AO bake | PASS | 6 maps in 994 ms (Body AO/curvature/thickness/position/normal + Hilt AO); 1002 non-AO maps skipped by design |
| 9 | glTF export | PASS | 2 outputs (baseColor "painted", normal); metallicRoughness skipped (missing maps) |
| 8 | Save-reopen | **PARTIAL** | layers=2 restored, sidecar byte-identical pre/post reopen; **mesh not restored** (mesh=False); set structure drifted (see below) |

Steps 7 (ground plane / displacement preview) and 10 (OBJ/GLB smoke) are outside this
driver's scope (not in the v1 journey); unchanged from the 12-15 baseline.

## Finding 1 — step 4 paint stroke writes no pixels (root-caused)

**Observation.** The stroke dirties the doc, but the Body tile-1001 sidecar is written
empty (every sampled texel `(0,0,0,0)`). Same empty sidecar sha as the 12-15 run, so this
is **not** a W-B2/B3/B4 regression — it has persisted 11+ days.

**The `dirty=True` signal is confounded.** `layer.add_fill` + `layer.add_paint` mutate the
document and set `dirty` *before* the stroke. A probe captured `dirty=True` in `ui.inspect`
*before* any stroke ran. So "stroke -> dirty" was never evidence the stroke painted.

**Decisive instrument — the paint engine is sound.** `cargo test -p umber-cli
--test agent_paint_ops` on `e428d668`: **12 passed, 0 failed**, including
`a_two_point_stroke_paints_where_it_was_sent`, `stroke_reads_back_and_undo_redo_are_exact`,
`stroke_on_a_layer_routes_to_its_own_plane`, and `saved_paint_survives_a_fresh_session`.
The agent `paint_stroke` op drives the SAME `umber-paint` engine + persistence the shell
uses, with exact UV coords and no pointer/Xvfb in the loop. Engine + save/reopen of paint:
proven green on this candidate.

**The GUI pointer stroke does not register on this display.** A standalone probe ran the
repository's own `check_seam_crossing_stroke` (the check that PASSED on 12-02 at
`4cbf8667`, tile 1001 1024²/1402 colors + tile 1002 4096²/3360 colors) with the window
finder patched to pid+geometry (headless Xvfb never propagates a window title). Result:
**"seam stroke did not dirty the doc"** — the synthetic xdotool drag at the pinned seam
coordinates produced zero paint activity (log shows only project-open + mesh-load). The
same code path that painted on 12-02 does not register today.

**Root cause (bounded).** On today's headless, window-manager-less Xvfb the synthetic GUI
pointer stroke is not delivered/registered as a paint stroke. Contributing factors, in
order of confidence:
1. **No WM -> unreliable synthetic pointer delivery.** `resize_window` fails (window stuck
   at 1296x729; the 12-02 run resized to 1478x941), so the active UDIM cell is ~56 physical
   px and Body's face-1 island is ~17x26 px inside it — below the threshold at which an
   integer-rounded xdotool drag reliably lands, and with no WM there is no focus/grab
   management for the pointer events.
2. **Environment drift vs 12-02.** The 12-02 "real-Xvfb" session is not provably the same
   display/GPU/driver state as today's `:97` on Intel HD 530 / Mesa 26.3.2. The comparison
   is not controlled.

**What this is NOT.** It is not a paint-engine defect (agent ops 12/12 green). It is not
proven to be a GUI product defect either — the pointer path could not be exercised, so the
GUI stroke wiring is **unverified on this candidate**, not verified-broken.

**Secondary observation — set routing.** The saved project carries three sets
(`TextureSet` 1024, `Body` 2048, `Hilt` 1024) with the fill+paint layers (ids 1,2) on
`TextureSet` and `active_texture_set: TextureSet`, while the mesh routes UV tiles to
Body/Hilt and `target_sizes.txt` says `tile-1001=Body`. `TextureSet` is the app's default
session-set name (`main.rs:3793` `.unwrap_or(Path::new("TextureSet"))`; test
`main.rs:8517`). So `layer.add_fill`/`layer.add_paint` created the layers on the default
session set, not the mesh's active tile set. This is recorded as a **product question**
(should layer creation route to the mesh's active tile set?) and a **harness note** (the
driver seeds Body/Hilt but the app's session set is TextureSet); it is not the cause of the
empty sidecar (the stroke never painted anywhere), but it would matter once the pointer
path is exercised.

## Finding 2 — step 8 reopen does not restore the mesh (dispositioned)

**Observation.** After quit -> relaunch -> `project.open`: `mesh=False`, `layers=2`,
sidecar byte-identical pre/post reopen (`16714dfd…`).

**Against the acceptance criterion.** Plan:149 requires "Save, quit, relaunch, and reopen
with **layer/set/pixel equality**" — not mesh restoration. The mesh geometry is external
(it arrives via `mesh.load` from the FBX; the `.umber` project persists project.json +
paint sidecars, never the mesh blobs — requirements.md:122 "assets referenced by hash,
never embedded blobs"). So:
- **Layer equality: PASS** (2 layers restored).
- **Pixel equality: PASS** (sidecar byte-identical across reopen).
- **Mesh restoration: not required by the criterion.** The driver's `mesh2` check is
  stricter than the acceptance row; reopen-restore-mesh is not a v0.1 gate. (Corroborated
  by the 11-20 fill open/save/reopen smoke `OPEN_SAVE_EXPORT_IDENTICAL=PASS`, which also
  never asserted mesh restore.)
- **Set equality: QUESTIONABLE.** The set structure drifted from the seeded Body/Hilt to
  TextureSet/Body/Hilt with layers on TextureSet (see Finding 1 secondary observation).
  This needs a disposition before step 8 can be called fully green on the set axis.

## Disposition (Task 2.4)

1. **Step 4 GUI paint path: UNVERIFIED on this candidate, blocked by environment.** The
   headless WM-less Xvfb cannot deliver a reliable synthetic pointer stroke. To certify the
   GUI paint path one needs either (a) a WM-enabled display where `resize_window` works and
   the UDIM cell is large enough, or (b) acceptance that the agent `paint_stroke` ops are
   the engine/persistence evidence and the GUI pointer wiring gets a dedicated real-desktop
   check (Task 2.3 desktop checks, which need Bessa's desktop). Do NOT call this a product
   P0 on current evidence.
2. **Paint engine + persistence: GREEN** on `e428d668` (agent_paint_ops 12/12).
3. **Set-routing question (layer.add_* lands on default session set, not mesh active set):**
   record in DECISIONS.md as a product question; resolve from observed behavior before any
   fix. Harness note: the dogfood driver should either add layers to the mesh's active set
   or rely on Base-layer strokes (the seam-check shape) once the pointer path is exercisable.
4. **Step 8:** layer/pixel equality green; mesh-restore is out of scope for the criterion;
   set-equality drift folded into the set-routing question above.

## Not done / owed

- No product code changed; this is an evidence re-run. No RED regression written (there is
  no confirmed product defect to pin yet — the pointer path is unverified, not broken).
- The push of this report waits for the wave close (docs-only, committed locally under lock
  `razul-v01-dogfood-rerun`); origin read-back is the origin gate.
- The GUI paint path and the set-routing question remain open until a WM-enabled display or
  Bessa's desktop is available.

## Receipts

- `cargo test -p umber-cli --test agent_paint_ops` @ e428d668: 12 passed, 0 failed (1.34s).
- Journey report: `~/.hermes/state/umber-dogfood/e428d668-rerun/journey-report.txt`.
- Probes: `seam_probe.py` (check_seam_crossing_stroke, pid-geometry finder) and
  `probe_paint.py` (target pinned 1024, inspect before/after) in the evidence root.
- Sidecar: `driver-run/proj/paint/tile-1001.png` 4096x4096 all `(0,0,0,0)`, sha
  `16714dfd47f2444d…` (== 12-15 run).