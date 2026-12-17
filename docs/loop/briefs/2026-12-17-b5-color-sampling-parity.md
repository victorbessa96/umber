# B5 Color Sampling parity check — brief (docs-only research)

Date: 2026-12-17. Author: Razul (dragon-direct, lighter-process research). Base `3fab054b937d770b7756f32bd3bd288f89b84b2c` (HEAD == origin/master at authoring). Scope: absorption B5 row (`docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md:81`, parity batch `:185`): "Color sampling: drag-accumulate blending picks; attribute-accurate corner-domain sampling (Blender 5.1 43cf72f1b8 7178bae1d1)". Two candidates evaluated against the live tree. No code, no behavior change.

## Verdict

**PARTIAL.** Candidate 2's UV half is ALREADY-HAVE (barycentric corner-domain UV resolution at every 3D pick). Candidate 1 (drag-accumulate blending picks) and candidate 2's color half (interpolated attribute-accurate color sampling) are ABSENT: every pick path samples exactly ONE nearest texel per click, and no pick path accepts a drag. The 2026-12-15 "eyedropper exists" state is true but does not prove parity — it evidences the click-pick, not either candidate behavior.

## Current evidence with file:line anchors (re-derived at HEAD `3fab054b`)

Candidate 1 — drag-accumulate blending picks: ABSENT.
- 3D viewport eyedropper is CLICK-ONLY by construction: `viewport.rs:1217-1221` gates on `response.clicked_by(PointerButton::Primary)` with the doc comment "a PRIMARY CLICK (not a drag — a stray orbit still works)" (`viewport.rs:1212-1216`); one `PickSample` per click (`viewport.rs:374`, `:1254`).
- The sample is a single nearest texel: `viewport.rs:1237-1243` — `read_tile` then `(uv * (dim - 1)).round()` nearest index, no accumulation, no blend.
- UV-view material pick is single-click too: `uv_view.rs:245-246` (`ctrl && alt && primary_clicked()`), one `MaterialPick` (`uv_view.rs:61-65`, set `:253-259`, taken once `:125-127`); `material_texel` (`main.rs:7743-7760`) is nearest-texel (floor `:7744-7747`), applied `main.rs:7799` and `:7837`.
- Shell routing: `main.rs:698-699` (arm sync), `main.rs:793-810` (Pick arm → `set_brush_color`; linear conversion `:797-804`). One sample in, one color out; no drag state, no sample history, no blending in the pick chain (grep: no accumulate/blend hit in any pick path).
- The Shift-hold pixel inspector (`uv_view.rs:596-629`) is read-only display, not a pick; the g4 color picker (`umber-gui/src/widgets/color_picker.rs`) has no texel sample (census `docs/loop/kill-reports/2026-10-19-display-chain-eyedropper.md:41-56`: "Only one site sets the brush color from a pick").

Candidate 2 — attribute-accurate corner-domain sampling: SPLIT.
- UV half ALREADY-HAVE: `umber_mesh::uv_at` (`raycast.rs:145-151`) resolves the hit UV by barycentric interpolation of the triangle's corner UVs (`interpolate_attr` + `lerp2`, `raycast.rs:31`), and every 3D pick routes through it (`viewport.rs:2415` `pick_with` → `uv_at`). Pinned by `pick_uv_center_hits_center_uv` (`viewport.rs:3402`), `pick_uv_corner_misses` (`:3912`), ortho picks (`:4009`, `:4229`).
- Color half ABSENT: after the accurate UV, every readback snaps to ONE nearest texel — `viewport.rs:1239-1242` (round), `main.rs:7744-7747` (floor), inspector `uv_view.rs:615-621` (floor + mirrored row). No bilinear/interpolated texel sampling on any pick path, though bilinear machinery exists in-repo (`umber-graph/src/nodes/spatial.rs:153`, `post.rs:318`) and is never wired to picking.
- Data-model boundary: `MeshData` (`umber-mesh/src/lib.rs:68-85`) carries positions/normals/uvs/indices/materials only — no per-corner color or general attribute domain exists to sample beyond UVs.
- Channel scope: 3D picks read baseColor only (`paint_state.rs:7229-7232` `read_tile`); the UV-view pick is channel-aware (`main.rs:7797` `active_channel()`, all-channel mode `main.rs:7820-7865`).

## Gap analysis

1. No drag-accumulate blending pick exists in any view (click-gated, single sample, no blend) — the whole of candidate 1 is missing.
2. Corner-domain UV accuracy exists; attribute-accurate COLOR sampling does not — picks quantize to one nearest texel, so a sub-texel pick can return the wrong-side texel instead of an interpolated sample.
3. Upstream exactness UNVERIFIED: Blender 5.1 commits 43cf72f1b8 / 7178bae1d1 semantics were not fetched (no external web per constraints); the absorption-brief candidate wording is the only source, taken at face value.

## Target and acceptance criteria (FUTURE Bessa-greenlit kill — NOT opened here)

Target files (exact lock wall for that kill): `crates/umber-app/src/viewport.rs`, `crates/umber-app/src/main.rs`, `crates/umber-app/src/uv_view.rs`, `docs/loop/queue.md` (`crates/umber-mesh/src/raycast.rs` only if a shared interpolation helper is extracted; the barycentric UV math needs no change).

Acceptance criteria:
1. Drag-accumulate pick: while the Pick tool is held and dragged in the 3D viewport (and Ctrl+Alt held in the UV view), consecutive samples along the drag accumulate into one blended result per the blend rule decided at brief time; a plain click keeps today's byte-identical single sample. Tests: `eyedropper_drag_accumulates_blended_sample`, `eyedropper_click_sample_unchanged_by_drag_path`.
2. Interpolated color sampling: pick readback samples bilinearly at the fractional UV instead of snapping to one texel, identity at exact texel centers (byte-identical to today there). Tests: `material_texel_bilinear_interpolates_fractional_uv`, `material_texel_bilinear_identity_at_texel_center`, `viewport_pick_fractional_uv_interpolates`.
3. No change to `MeshData`, `uv_at`, or the display chain; i18n keys both locales only if new user-facing strings appear (CLAUDE.md rule 7).

## Verification plan

- This research: `python3 scripts/check-layers.py` + `python3 scripts/scorecard.py --check` (docs gates); every anchor re-read at HEAD before writing.
- Future kill: standard wave battery at consumption (rustfmt, clippy -D warnings, `cargo test -p umber-app` under flock, layers, scorecard), RED-GREEN per criterion with the named tests.

## Walls and non-goals

- No implementation code in this lane; no future behavior-changing kill opened (Bessa greenlight required).
- No external web sources; upstream semantics stay UNVERIFIED and named.
- No edits to pre-existing docs; single queue append only.
- Non-goals: vertex-color attribute domains (no substrate), pick-into-mask/alpha channels, GPU-side sampling, 3D-viewport material pick (separately deferred by the 2026-11-24 report).

## Runtime non-coverage

- No app launch, no GUI session, no cargo: all claims are code-reading at HEAD `3fab054b`. Click-only gating is structural (egui `clicked()` / `primary_clicked()`), not inferred from behavior runs.
- Existing pick tests were NOT re-run (docs-only wall); names and assertions read from source. Ad-hoc verification only — not suite green.

## Disposition

Docs-only research landed with this brief + kill report `docs/loop/kill-reports/2026-12-17-b5-color-sampling-parity.md` + queue row 662. Gap recorded; the two acceptance criteria are the ready-to-brief target if Bessa greenlights. Nothing else in the tree touched.