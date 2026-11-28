# Umber — Requirements

> Wave-0 consolidation of the research corpus (docs/research/01–05). This is the component-and-capability contract that drives the wave plan and the eventual per-subsystem specs. Provenance: every section cites its research source. Priority tags map to waves.

**Sources:** [01] Substance Painter inventory · [02] competitor landscape · [03] Rust ecosystem survey · [04] next-gen capability bar · [05] brush-engine architecture.

**Priorities:** P0 = professional floor (cannot ship v0.1 without) · P1 = differentiator (wins users, post-0.1 but on the roadmap) · P2 = moonshot (2+ years). Wave tags show where each lands.

---

## 1. Painting tools (brush engine) — [01][05]

| Requirement | Priority | Wave |
|---|---|---|
| Stamp-based brush engine: size, flow (per-stamp, pressure-bindable), stroke opacity (per-stroke, end-of-stroke), spacing (dabs-per-radius, residual partial-dab carry), angle, alignment (camera/tangent-wrap/tangent-planar/UV), jitter quartet (size/flow/angle/position) | P0 | 2 |  ✓ built (`47d8fed` + `487fd49` + `90ec048`, C2-11) — size/flow/opacity/spacing (`579eb09` conditioning/spacing carry; `d58bdb4`-`57ce764` preset surface); bitmap stamps + per-dab angle (`StampAngle`: none / stroke / random) in the dab shader (`47d8fed` engine, `487fd49` brush); the jitter quartet — size / angle / position / flow per dab — in `BrushParams` (`90ec048`; `dab_adapter.rs:105-231`), panel rows `3f73aa33` (`brush_panel.rs:1318-1380`), keys `en-US.ftl:428-431`; falloff curves ✓ built (`d0309e1`). v1 boundary: alignment is the stamped/tangent set (no camera-aligned mode) —
| Pressure dynamics mapped through input→curve model (MyPaint-style); log-radius; `opaque_linearize` flow semantics (per-stamp flow with per-stroke accumulation = Krita wash-mode; Build-up mode as alternative) | P0 | 2 | ✓ built (`1c730da`) — WashMode { BuildUp, Wash }, the opaque_linearize math, the preset round-trip |
| Lazy mouse (radius-based stroke offset smoothing) + one-euro filter smoothing (Casiez CHI'12) with Krita-style stabilizer panel (samples@min/max speed, delay dead-zone) | P0 | 2 | ✓ built (lazy_mouse.rs, the stabilizer panel rows) |
| Hardness/stamp falloff (radial gradient dabs); alpha source: bitmap textures + procedural | P0 | 2 |  ✓ built (umber-brush radial falloff + umber-graph procedural sources) —
| Eraser (sets layer alpha to zero — non-destructive; per-channel enable) | P0 | 2 | ✓ built (`21e1290`) — v1 boundary: seam-mirroring skipped (the retouch gate) |
| Fill layer + fill projections: UV, Tri-planar, Planar, Spherical, Cylindrical | P0 | 3 (fill layer ships with its projections — no projection-less staging) | ✓ built (`12124f3`) — the five projections, WriteRegion path, panel, 12 tests |
| Smudge (sample+blur blend), Clone (source offset + follow-stroke) | P1 | 3 | ✓ built (`2fbfc7e`) |
| Symmetry: mirror (axis+offset+manipulator) and radial (count, flip U/V) — brush + fill-layer projections | P1 | 3 | ✓ built (`2689fa8`) |
| Straight-line constraint; angle snap | P1 | 3 | ✓ built (`33b796f`) |
| Polygon fill (triangle/polygon/mesh/UV-chunk pixel-mask fills) | P1 | 3 | ✓ built (`1329e8d`) |
| Quick mask (temporary painted mask, invert) | P1 | 4 | ✓ built (`e4492ba`) |
| Path tools (paint/erase/smudge along 3D curve; per-vertex size+opacity; filled path) | P1 | 5 | ✓ built (`cb3e435`) |
| Brush presets (.abr import optional; native preset files) | P0 | 2 | ✓ built (`f18a0ce`/`0d49d83`/`57ce764`) |
| Seam-aware stamping: strokes crossing UV seams land consistently in both islands; 3D-space-neighbor padding/dilation | P0 | 2 | ✓ built (`fb984d1`..`7106a79`) |
| Stroke evaluated in 3D space, not per-tile (works single-tile; UDIM cross-tile continuity arrives with UDIM in Wave 4) | P0 | 2 | ✓ built: 3D-space evaluation (`708ae8a`), per-event UDIM routing (`82c694c`..`10cdffa`), and frozen-frame continuity (`a4e98749` design): original events keep smoothing and residual spacing across tile transitions (`paint_state.rs:26-31,6023-6037`); dabs route across the pointer's previous/current tile with density-scaled radius, mirrors keep tile-local conditioning, and same-frame output stays byte-identical |
| Paint-what-you-see projection modes beyond UV (Mari-style paint buffer) | P1 | 4 | ✓ built (`b2306c6`) — v1 live-raycast; the deferred Mari buffer = the named follow-up — **LANDED 2026-11-07 (`93877796`, row 272): the stroke buffer (option A of docs/specs/pwys-stroke-buffer-design.md) — the stroke's raycast is frozen against the camera at stroke start, so the camera may now move mid-stroke (the pointer navigation stays with the stroke; the camera keys run during it)** |

## 2. Layer + channel system — [01]

| Requirement | Priority | Wave |
|---|---|---|
| Texture sets (per material/mesh UV set); per-set channel stack: baseColor, roughness, metallic, normal, height, emissive, opacity, AO + user channels | P0 | 1 (model), 2 (full) |  ✓ built (`7d5251f` tile-aware TextureSet + `579eb09` channel stack) —
| Layer types: paint layer, fill layer; folders with passthrough | P0 | 2 |  ✓ built (`579eb09` stack + `12124f3`/`21e1290` fill/eraser kinds) —
| Per-channel blending mode + opacity; blending computed in linear space per channel | P0 | 2 |  ✓ built (`21e1290` core-12 math + blend census 15) —
| Blending modes: full pro set (~32: normal, passthrough, multiply, screen, overlay family, HSV modes, normal-map combine/detail) | P0 core 12, full set 4 | 2/4 | ✓ FULL SET BUILT — 32 variants (`umber_core::BlendMode`): the separable 14 + Passthrough, the contrast family (Overlay/SoftLight/HardLight/ColorDodge/ColorBurn/LinearBurn/VividLight/LinearLight/PinLight), the arithmetic family (Divide/InverseDivide/Subtract/InverseSubtract/Exclusion/AddSub), the HSV family (Tint/Saturation/Color/Value via the linear-space HSV cylinder), the normal-map family (NormalCombine Whiteout + NormalDetail RNM + NormalInverseDetail, `is_normal_map`-gated), Disable/Replace; each mode's math documented in-variant with guards (ColorDodge's divide-by-zero, the VividLight mid-gray no-op). v1 boundaries: PerChannel routing (`blend_rgb`-only for the non-separable families) = the named follow-up — **Replace's opacity-bypass LANDED with the W-C3b sweep (`b5a60b1`, pushed `089b1a4`): the bypass gates coverage `o_gate = 1.0` with presence-gated `sa` on the CPU oracle and the WGSL stack alike — even at opacity 0 a Replace layer replaces — pinned by `replace_bypasses_opacity_and_alpha_grading`; the old fold test's blanket alpha assert carries the named Replace exception**; **PerChannel picker K1 LANDED `4383e303`: only Tint/Saturation/Color are hidden on scalar-semantic channels, Value stays everywhere, normal=31, color semantic and the empty layer-compositing context=28, scalar/unknown non-empty=25, saved-document/driver behavior unchanged. Full app 1,260/0, replacement review SHIP** |
| Masks: grayscale paint mask, bitmap mask, black/white; mask stacks with effects | P0 | 2 | ✓ built (`770162f` the wave-1 masks kill + `21e1290` ID-mask arm): lazy per-(layer,tile) u8 mask planes in the paint session (a fresh plane starts WHITE — attach is a no-op gate), stroke routing via `mask_edit_layer` (a mask stroke paints NEITHER the layer NOR the quick mask — one gate per stroke), the compositor's `cov = src_alpha × opacity × mask` gate on both CPU and GPU paths (`mask_tex` binding 3 + the per-layer enabled flag; absent ≡ all-255, byte-identical to pre-mask); the Layers panel's mask section (attach/toggle/select/detach); resize drops the set's planes (the same rule as quick mask). The C1 review's critical-6 territory CLOSED. v1 boundaries: bitmap-mask import (file-based masks) + mask stacks-with-effects = the named follow-ups |
| Layer instancing (source-edits propagate, cycle detection) | P1 | 4 | ✓ built (`4cbaf21`) |
| Anchors (reference any layer/channel/mask as generator input within same texture set) | P1 | 4 | ✓ built (`4cbaf21`) |
| Per-channel resolution; in-app 4K default (8K export → §6, single source of truth) | P0 | 2 |  ✓ code (`133dd12`): DEFAULT_TARGET_SIZE=4096 (paint_state.rs:589), per-texture-set size via the Texture Sets panel's SIZE_PRESETS combo, persisted in the project; the 8K-only VRAM note preserved; per-set/per-channel sizes = deferred v1 boundary (module docs) — reachability = Gate 0; per-SET sizes ✓ built (`2564c17f`) — each set owns its size in the paint session + `paint/target_sizes.txt` (v1 global migrates onto every set), per-CHANNEL sizes ✓ built (`f4e7524`): channel overrides in the paint session (BTreeMap, sorted), `channel/<set>/<channel>=<WxH>` sidecar lines (additive — pre-channel files byte-unchanged), the panel's per-channel rows with the inherit-or-preset combo; overrides land AFTER set resizes and BEFORE PNG uploads on load (the override wins; no silent resample) |
| UDIM multi-tile texture sets; per-tile resolution; cross-tile painting | P0 | 4 (data model from 1) | ✓ built: multi-tile sets, per-tile resolution, per-event cross-tile painting (`82c694c`..`10cdffa`), and frozen-frame stroke continuity (`a4e98749` design; `paint_state.rs:26-31,6023-6037`). Original-event dabs inverse-map to global UV and route across the pointer's previous/current tile with density-scaled radius; mirrors retain tile-local conditioning and direct staging; finish tails use the same frame conversion |
| Smart materials (folder presets applied with mesh-map-driven generators) | P1 | 4 | ✓ built (`4cbaf21`) — worn-metal + painted-wood examples ship |
| Dynamic material layering (shader-declared sub-stacks) | P2 | 6+ | ◐ v1 built (`f85cb0aa`,`2c6497ec`): graph-declared channels and the live refresh driver (`material_layer.rs:1-20,836-860`); full multi-entry shader-declared sub-stacks remain the post-v0.1 boundary |
| Storage formats per channel: sRGB8/RGB16/RGB16F/RGB32F | P0 | 2 |  ✓ built (`579eb09` tile store formats) —

## 3. Baking engine — [01][04]

| Requirement | Priority | Wave |
|---|---|---|
| Bakers: AO, normal (mesh + high→low), curvature, position, thickness, ID (material/vertex/mesh), height, bent normals, opacity | P0 (AO/normal/curvature/position/ID first) | 3 |  ✓ built (`620847f`→`ed23d0b` the P0 baker set; `83099d7` bake-all tangent normal) —
| Common settings: output size, dilation width, antialiasing (supersampling), ignore backfaces, low-as-high toggle, match by mesh name | P0 | 3 |  ✓ built (`af8b31b` settings rows; dilation `6df5824`+`a04e243`) —
| Cage: distance-based + custom offset; front/back projection distance | P0 | 3 |  ✓ built (`3733e5e` cage viz + settings; probe distances in `620847f`) —
| Compute-shader raycast/bvh bake path (no RT hardware dependency); wgpu ray-query acceleration when stable | P0 | 3 |  ✓ built (`620847f` compute-shader raycast core; ray-query deferred to wgpu stability) —
| Skew correction: paintable skew map + edge protection (Marmoset-class bake polish [02]) | P1 | 5 | ✓ built (`3733e5e`) |
| Auto-rebake of affected regions on parameter change | P1 | 5 | ✓ built (`3733e5e`) |
| Baking mode UI: per-set/per-map checklist, bake log with jump-to-setting, cage visualization | P1 | 3 (log) / 5 (viz) | ✓ built (`3733e5e`) |

## 4. Procedural system (original — .sbsar is legally untouchable) — [01][04]

| Requirement | Priority | Wave |
|---|---|---|
| Original node-graph engine: DAG, topological eval, dirty-region propagation; graphs serialize as **MaterialX documents** — nodes with MaterialX standard-node equivalents map to standard nodes; painter-specific nodes ship as **declared custom nodedefs** (consuming DCCs read the document and evaluate what they support; no automatic full-fidelity interchange is claimed) | P0 | 4 | ✓ built (`c7185e2` DAG/topo/dirty eval; `2a5c1be` MaterialX serialization with declared custom nodedefs; `8590ae2` GPU arm) —
| Node set v1 (~40 core): noise family (perlin/value/worley), gradients, patterns, blur/sharpen, levels, curves, color ops, direction warp, flood fill from masks, edge detect, histogram ops | P0 | 4 |  ✓ built (`c7185e2`→`2a5c1be` engine+mtlx+node set; `8590ae2` GPU arm) —
| Generator nodes driven by baked mesh maps (AO/curvature/position/WS-normal inputs plumbed automatically) | P0 | 4 |  ✓ built (`abf04b6` externals + `b2306c6` live raycast sources) —
| Smart masks (effect-stack presets) | P1 | 4 | ✓ built (`4cbaf21`) — the edge-wear example ships |
| Example-based texture synthesis (EmbarkStudios/texture-synthesis style) as first-class generator primitive | P1 | 4 | ✓ built (`b0dba14`) — the synth node: 3-level pyramid, neighborhood+coherence scoring, Tiled/RandomWalk/Inpaint, 11 judgment calls stated in-module, 7 tests |
| Graph evaluated on GPU (WGSL compute passes per dirty tile) | P0 | 4 | ✓ built (`8590ae2`) — GraphGpuEvaluator, 20 entry points, total hybrid routing (the per-pixel families GPU; the globals/assets/guests CPU through the same registry) |
| Community extension API for nodes (see plugins §10) | P1 | 6 |  ✓ built (umber-plugin-sdk: umber_node/Image/Params surface; the wasmtime host in umber-wasm) —

## 5. Viewport + shading — [01][03][04]

| Requirement | Priority | Wave |
|---|---|---|
| PBR viewport: **OpenPBR 1.1 über-shader in WGSL** (native channel model = OpenPBR parameter names; spec is ASWF/Apache-2.0 with reference C++ to transliterate) | P0 | 1 (basic Blinn-Phong-ish PBR), 2 (OpenPBR + conformance suite) |  ✓ code, REACHABLE: the über-shader exists AND the mesh pass samples the bound paint tile (UV attr `renderer.rs:37`, `paint_tex` sampling `shaders.rs:135/202`, app bind `viewport.rs:401` — critical 1 closed by B1, `e802f92`+`9455885`); paint is visible in 3D, Gate-0-verified end to end (`15c072e`, CI run 38255484123 both platforms) — the C1 audit's 1b re-mark: the old NOT-REACHABLE clause was falsified by the core-loop work |
| IBL environment lighting (HDR env maps, exposure, rotation, blur) | P0 | 1 (bundled env maps; HDR file import lands W2 with image import) |  ✓ built (`342e8f1` hemispherical; `8065908` env-map convolve; `05a5f1c` specular prefilter) —
| View modes: lit / unlit single-channel solo (±display transform) / mesh-map preview | P0 | 1 | ✓ built (`f1159d1`) — v1 boundary: solo/preview render from bound data (texture bindings follow-up); audit worklist #12 (height→normal live) partly closes that follow-up for Lit — ✓ code, golden-pinned (`861ca9a7`): a real height texture (mesh-pass binding 12, gated `PaintParams::HAS_HEIGHT_TEXTURE`) perturbs the Lit normal per frame via a screen-space surface-gradient (`shaders.rs::height_perturbed_normal`, `renderer.rs::set_height_texture`/`MeshBuffers::write_paint_params`, golden tests `height_stroke_perturbs_the_lit_normal` + the flag-off regression, `861ca9a7`). v1 boundary RESOLVED by the W-C3b sweep (pushed `089b1a4`): true per-vertex tangent frames LANDED the mikkTSpace way (`d7eea57` — the curved-mesh TBN the height gradient needed, no longer per-facet), and the Solo/Preview height arm reads the bound height channel (`230d730` — no longer mid-gray, `view_mode.rs`'s doc updated); REACHABLE end-to-end (landing (c), `be11fe5`): the per-channel tile pool (`dc5c2c9` — TileTargets, lazy channel routing, the nested save layout) gave PaintState its channel dimension; `bind_paint_target`'s height arm binds the active tile's height-channel target through `MeshBuffers::set_height_texture` (read-only — `PaintState::channel_target` never materializes), so a height stroke perturbs the Lit normal the same frame. The wiring test `channel_target_routes_read_only_never_materializes` pins the routing; the renderer goldens (the heightnormal kill) pin the shader. See `docs/loop/kill-reports/2026-10-12-height-normal.md`. |
| 2D UV view alongside 3D view (synchronized) | P0 | 2 |  ✓ built (`8128dff` panel + `8a1c142` live paint canvas) —
| Camera: orbit/pan/zoom, perspective + orthographic | P0 | 1 |  ✓ built (`40f3e5d`) — `Projection::Orthographic` (`camera.rs:35-48`); `P` toggles while the viewport is hovered (viewport-local key, not in `BINDINGS`); orbit/pan/zoom from `93e0140` |
| Wireframe overlay; grid | P1 | 2 | ✓ built (`09eb4e9`) |
| Displacement preview | P2 | 6+ | ✓ built (`9e0517bf`): height-map vertex displacement preview with default-off overlay toggle and strength control; CPU reference parity is pinned in `umber-mesh`. Hardware tessellation remains an upgrade-gated post-v0.1 posture, not a claim of this feature. |
| Post-effects stack (DoF, bloom, vignette, sharpen, tone-map) | P1 | 5 | ✓ built (`86e77ff`+`a523647`+`112b378`) — the model + WGSL + PostStack + panel; the mesh pass → HDR texture → PostStack → LUT wiring LANDED (`postfx_viewport.rs:6-13`, viewport.rs:266-324); the chain PERSISTS through the project (the postfx settings carry, `f35cf48` — additive: pre-postfx files load as the identity chain; the C1 audit's 1c boundary CLOSED) |
| HDR surface output (wgpu 30 SurfaceColorSpace; DX12/Metal, Vulkan driver-dependent) | P1 | 5 | ✓ built (`eaa776a`) — the capability model + probe + panel, with the honest v1 boundary PROVEN in-module: eframe 0.36 exposes no format/colorspace hook (preferred_framebuffer_format hardcodes 8-bit SDR); the surface switch gates on an eframe upgrade |
| Custom user shaders (WGSL plugins replacing GLSL import) | P2 | 6 |
| Performance floor: 60fps viewport on mid-range GPU with 1M-tri mesh + 4K texture set | P0 | 1 | ◐ code + partial measurement (`e4925a1` facade+HUD+soak; `input_photon.rs` protocol) — `perf/baseline.json` exists and the nightly gates a same-job A/B RATIO. The RTX 3070 record is 1,002,252 triangles plus a **resident-but-unsampled** 4K set (`ref_scene.rs:11-17,343-348`), p95 0.2034 ms against 16.7 ms (`docs/perf/protocol.md`); it does NOT satisfy the full sampled-4K requirement. Binding and measuring the 4K set on real hardware remains an open HW gate |

## 6. Export pipeline — [01][04]

| Requirement | Priority | Wave |
|---|---|---|
| Template-driven export: naming tokens ($mesh/$textureSet/$udim/$colorSpace/$srcMap/$layerName), folder mapping, saved-as-files presets | P0 | 3 |  ✓ built (`51ae037` dialog + `1cf058a` $udim token) —
| Channel packing (ORM etc.); per-output RGB/R/G/B/A/grayscale slot mapping | P0 | 3 |  ✓ built (`a1490ad` ORM packing) —
| Engine presets: glTF metal-rough, Unreal (packed, DX normals), Unity (HDRP/URP, GL normals), Blender Principled + the long tail as community presets | P0 first 4 | 3 |  ✓ built (`a1490ad` the four presets) —
| Bit depths 8/16/32F; formats: PNG, EXR, TIFF, JPEG (via image/exr crates); dithering option | P0 | 3 |  ✓ built (PNG/EXR via image+exr; dithering closed per `08cf3ab`) —
| Normal-convention conversion (DirectX vs OpenGL Y-flip) at export | P0 | 3 |  ✓ built (`a1490ad` DX/GL per preset) —
| Padding: dilation (finite/infinite), transparent/default-color fill; 3D-neighbor aware | P0 | 3 |  ✓ built (`6df5824` UV-padding + `a04e243` infinite) —
| 8K export (up-sampled from 4K in-app) — canonical row for this requirement (also referenced in §2) | P1 | 5 |  ✓ built (`cd668a3`) —
| PSD export (layered) | P2 | 6+ |  ✓ built (`40909ea` ag-psd round trip) —
| PSD import (flatten-on-import; layer maps to texture-set layers) | P3 → P2 delivered | 3 | ✓ built (`a4bf81a`): composite-first (Photoshop's own flatten, verbatim), the honest fallback rasterizer (pixel layers bottom-to-top, group opacity, 1:1 masks, real blend math for normal/multiply/screen) with every deviation reported, never silent; unsupported color modes refuse typed; the Assets panel section + drop routing wired; layer-maps-to-texture-set-layers = the named v2 (always the report's last line) |
| MaterialX document export (OpenPBR nodedef + image/UDIM tokens) — "beyond raster" interchange | P0 | 3 (basic), 4 (full) |  ✓ built (`14d98fa` + `897e323` mtlx+USD) —
| USD export (textures + .usda + material binding via UsdShade→OpenPBR) | P1 | 5 | ✓ built (`897e323`) — the importer round-trip proven at runtime, 8/8 tests |
| OBJ geometry + material/MTL export (deterministic v/vt/vn/f, mtllib/usemtl, passthrough texture references, typed failures, real load/load_obj round-trip) | P1 | 6 | ✓ built (`8c9be579` geometry; `d874fa54` material/MTL) — bounded names and documents, typed ragged/over-cap/write failures, nonfinite metadata sanitization, canonical path/symlink containment, packed-channel refusal, and concrete per-tile OBJ/MTL pairs re-importing through both `load` and `load_obj`; GLB geometry is separately built (`f949199c`) |

## 7. Import — [01][03]

| Requirement | Priority | Wave |
|---|---|---|
| glTF/GLB (gltf crate), OBJ (tobj), PLY | P0 | 1 |  ✓ built (`fa393d2` glTF/GLB+FBX; OBJ/PLY in umber-mesh) —
| FBX via ufbx (MIT C lib, official Rust bindings — the only credible route; Autodesk FBX SDK is non-redistributable) | P0 | 1 |  ✓ built (`fa393d2`) —
| USD import (openusd pure-Rust: usda first, usdc when stable) | P1 | 5 |  ✓ built (`a17e1c8` usda hand-parser + `19ccc42` usdc; **usdz only since `6c68ce7`** — `19ccc42`'s usdz arm called the bare-crate reader on the zip, so no valid `.usdz` ever loaded until the 2026-10-15 mesh hardening; found by the mesh panic hunt) — and the walker goes past the first layer since the W-C3b sweep's usdz-sublayer-walk kill (`d36cfb1` — load_usdz walks the sublayer stack: root precedence, authored order, in-package resolution, cycle-guarded + depth-bounded, escaping paths rejected; pushed `089b1a4`). |
| Image formats: png/jpeg/tiff/exr/hdr (image + exr crates); SVG (later) | P0 (png/exr) | 2 |  ✓ built (`5d4fcccc` SVG parser + rasterizer, `06d29936` CLI `stencil`; png/exr first-class via image+exr) — stencil SVG rasterizes at import (2048² cap, 16 MiB input budget); editable vector paths import through K5b–K8i with compound geometry, inline styles, CSS2 `rgb()` and `rgba()` (`8baf5e2d`), canonical hex+opacity export, and typed malformed/overflow refusals |
| Mesh-map import by naming convention (TextureSetName_map) | P1 | 3 | ✓ built (`00ee9d7`) — the folder-drop importer, every import a new layer, the unmatched report |
| ~~Never: .spp~~ — REVERSED for IMPORT ONLY (binding ruling 1, 2026-10-12): the .spp reader crate exists (`30b966e` umber-spp — HDF5-subset, clean-room from published community docs per docs/research/spp-hdf5-layout.md; every HBO graph reports not-imported by era, never an error; writing .spp stays the hard wall). .sbsar execution stays the hard wall | split | — | ✓ built (`30b966e`) — read-only import through `crates/spp`, writing stays the permanent wall |

## 8. Project format (.umber — the .spp kill-shot) — [04]

| Requirement | Priority | Wave |
|---|---|---|
| Project = directory; `project.json` (scene, texture sets, settings) + per-layer JSON files (diffable, mergeable) | P0 | 2 |  ✓ code (`579eb09` .umber format + `015bf0` journal + `d834d77` the paint sidecars); reachability = Gate 0
| Textures as content-hash-named PNG/EXR tiles (git/LFS friendly; assets referenced by hash, never embedded blobs) | P0 | 2 | ✓ code (AssetStore round-trip tested in isolation); paint saves route every sidecar artifact through the AssetStore under a crash-safe manifest commit (`e4ad8b73`); the sidecar files stay authoritative for reopen, and AssetStore GC is built through `asset_gc::collect` plus `umber gc` / `assets.gc` (`asset_gc.rs:413-418,525-569`, `control.rs:451-481`)
| Save/load round-trip determinism (CI-tested: save→load→export identical bytes) | P0 | 2 | ✓ code (`d834d77`): paint pixels persist as PNG sidecars (tile-1001 v1, Linear transfer, WriteRegion reload; the GPU round-trip test rides CI/lavapipe; AssetStore routing + atomic commit ✓ built (`e4ad8b73`), old-or-new reopen pinned by a fault-injection test) — reachability = Gate 0 |
| Autosave + crash recovery (journal) | P1 | 5 | ✓ built (`015fbf0`) |
| Merge story documented (per-layer files = two artists editing different layers never conflict) | P1 | 2 (doc) | ✓ built (`a26d5e1`) — docs/merge-story.md: the five properties, the workflow, the honest limit |

## 9. Color management — [01][03][04]

| Requirement | Priority | Wave |
|---|---|---|
| Scene-linear working space, OCIO v2 configs (ocio-rs, vendored build) incl. ACES 2.0 CG/Studio built-ins | P0 | 2 (viewport), 3 (full configs) | ✓ built (`60b04d0` bundled + `9a1a808` adoption): the vendored OCIO 2.5 C++ build runs (registry enumerates 8 configs, the ACES 2.0 CG/Studio pair pinned); the Display panel ADOPTS a config + display space (the ocio feature) — selection persists in the project (DisplaySettings::ocio, additive), the preview strip + GPU LUT read the scene-linear→display processor (exposure before, gamma after), stub builds render the honest disabled section. Real-mode LUT test pins the transform on the live bundled OCIO |
| Per-channel color-managed flags (baseColor yes; roughness/metallic/normal = data) | P0 | 2 |  ✓ built (`21e1290` census's per-channel flags) —
| ICC profile embed on export (lcms2) | P1 | 3 | ✓ built (`1e3a139` the iCCP writer — png crate writes the chunk natively, NO lcms2 needed; `driver.rs` wires it: every color-managed PNG8 embeds the bundled sRGB profile, data maps stay unprofiled per the §9 rule; 80/80 export tests) |
| Display transform via GPU LUT (OCIO GPU shader extraction → 3D texture) | P0 | 2 |  ✓ built (`146d7a0` the GPU display LUT on the pixels; `956ecdd` panel) —

## 10. Platform, input, plugins, distribution — [03]

| Requirement | Priority | Wave |
|---|---|---|
| Windows 10/11 + Linux (Vulkan 1.3; DX12 on Windows) | P0 | 1 |  ✓ built (CI both platforms green through the era) —
| CI on GitHub Actions: windows-latest + ubuntu; headless GPU tests via **lavapipe (Linux) and WARP (Windows)** — the Windows path is named, not silently assumed | P0 | 1 |  ✓ built (ci.yml: lavapipe named+installed; WARP on windows runner) —
| Stylus/tablet: **owned `stylus` crate** — Windows dual-path (Windows Ink WM_POINTER + Wintab32 polling), Linux (Wayland zwp_tablet_v2 + X11 XI2); pressure/tilt/proximity/hover; fork/absorb octotablet; upstream to winit | P0 | 1 (windows-ink basic) → 2 (dual) → 5 (matrix) | ◐ partial — XI2 backend enabled for the app (`crates/umber-app/Cargo.toml` features `["xi2"]`), with live hierarchy hotplug re-query (`5d874bfb`): `XI_HierarchyChanged` is selected, fresh `XIQueryDevice` results swap atomically on success, failure preserves known-good mappings/erasers, and the notification emits no `SourcedEvent`; pressure via raw `Event::Touch` ✓ (row below); winink passive decode in tree (`crates/stylus/src/winink.rs`, 307 lines, `#[cfg(all(windows, feature = "winink"))]`); the live WndProc hook + HWND hand-off and Wintab32 polling remain open (verified 2026-11-10) |
| Pressure into paint pipeline bypassing egui input (winit raw events → canvas) | P0 | 2 |  ✓ code (`f867215` + `6430623`): the digitizer's per-event force flows via the RAW `Event::Touch` stream (single pens included — `multi_touch()` returns None below 2 touches and never carried a pen; cross-review finding on f867215, fixed same-night) → begin/extend_screen_point_pressured → begin_stroke_styled (None/0.0→1.0 fallback; the can-fail alpha-difference test rides CI); the stylus crate's OWNED pen backends (winink, XI2) = the follow-up for tilt/proximity/eraser — reachability = Gate 0 |
| Plugin runtime: wasmtime + WASI 0.3 component model (sandboxed; host-API for stamps/ops — plugins orchestrate, never execute inner paint loops) | P1 | 6 |  ✓ built (umber-wasm + umber-plugin-sdk; `plugins.rs` host API) —
| **AI-assisted texturing — P2 research track, out of v0.1** (docs/research/04 §13: Painter has no first-party AI; local-first inpainting/seamless-tile generation via candle or sidecar is the open flank). v0.1 ships only the plugin/provider-interface design hook (Wave 6); delivery is post-0.1 | P2 | 6 (interface only) | ✓ built (the interface: `provider.rs` — TextureProvider + the WASM-safe FnProvider, ProviderRegistry with local-first resolution, GenerationRequest/Result/Provenance, no_std zero-dep, 11 tests; delivery itself stays post-0.1 per this row's own boundary) |
| Scripting/automation: headless CLI (bake/export/render-batch), project format is the API | P1 | 6 |  ✓ built (`5327294` bake-all CLI + wave-6 batch.rs) —
| Distribution: cargo-dist (GitHub releases + shell/PowerShell installers; **no MSI**: the installers design dropped it, C2-19), Flatpak + AppImage on Linux; CI on windows-latest + ubuntu with lavapipe GPU tests | P0 (CI) | 1 (CI), 6 (installers) | ✓ alpha proven: `v0.1.0-alpha.1` published 2026-11-16 with Windows/Linux app+CLI archives, shell/PowerShell installers, checksums, source archive, and distribution manifest; all archives were under the 150 MB budget. Flatpak is pinned to the alpha tag. The alpha is unsigned by decision; signing and a production Flatpak/AppImage publication remain final-release work. |
| Profiling: tracy-client + profiling facade from day one | P0 | 1 |  ✓ built (`e4925a1` facade spans + HUD; tracy feature-gated) —

## 11. UI shell — [01]

| Requirement | Priority | Wave |
|---|---|---|
| Dockable panels (egui_dock): layer stack, properties, assets/shelf, texture-set list, history, display settings, export dialog | P0 | 1 (shell) → 2 (dense) |  ✓ built (`ba9fecc`→`e1321a1` dock shell; every panel listed exists in main.rs) —
| Brush properties panel: input→curve editor (MyPaint model), flow×opacity, stabilizer, jitter quartet [05] | P0 | 2 |  ✓ built (`3f73aa33` panel rows + `90ec048` engine) — curve editor, flow×opacity, stabilizer (`d58bdb4` live preset editing + curve editor; stabilizer rows in brush_panel), falloff combo (`9a47fa0`); the stamp switch, angle mode and the jitter quartet rows land with the engine params (`brush.jitter-*` keys, `en-US.ftl:428-431`) —
| History window (session-global, click-to-time-travel; not persisted) | P1 | 2 | ✓ built (`9af4c2f`) + **Bakes/Export record_context LANDED `364b082e`: every completed bake enqueues once and drains independently of the CURRENT worker, successful exports record in the real success arm, failures/early refusals add no row; real 8x8 export evidence and full app 1,266/0; R4 SHIP** |
| Dark pro theme, 4K-DPI scaling | P0 | 1 | ✓ built (egui native DPI; `77ec811`→`c51fc1a` the umber theme tokens) — icon-raster + merged baked atlas are live (`e737960c`, `icons.rs::load_baked_atlas`); `assets/icons/atlas/manifest.json` has `missing: []`, ten Tool IDs and twenty Panel IDs, and startup loads the merged atlas (`main.rs:2629`). HiDPI uses native scale ≥1.75; any load failure keeps the empty atlas without aborting startup |
| Node-canvas widget (custom, for graph editor) | P0 | 4 |  ✓ built (`abf04b6` graph panel + graph_canvas.rs) —
| Localization (EN first; architecture i18n-ready) | P1 | 5 |  ✓ built (`e493c60` fluent catalog, 396 keys en-US + pt-BR) —

## 12. Performance budgets — [02][05]

| Budget | Target |
|---|---|
| Input-to-photon (stylus event → composited pixel on screen) | < 20 ms at 60Hz, measured by timestamp instrumentation (protocol in docs/perf); drain-events-then-acquire frame loop [05] |
| Stroke throughput | 4K texture set, no dropped dabs at 200Hz input streams |
| Viewport | 60 fps sustained (frame-time P95 < 16.7ms) on the reference GPU class (one named mid-range GPU — e.g. RTX 3060 / RX 6600 class, current driver), 1M-tri mesh, 4K set |
| Undo RAM | 100 steps at 4K within ~2 GB (dirty-tile snapshots + cumulative merge), soak-tested in CI [05] | ✓ code (`f78e6c1`): every stroke (paint + retouch) snapshots dirty rects on the shared UndoStack; the envelope is 64 entries / 256 MiB — inside the 2 GB/100-step budget, with the byte budget the RAM guard at 4K. Cumulative merge (`37025d57`), merge-below-top, and split-redo are built (`umber-core/src/undo.rs:136-197,345-356`), with the History-panel split action at `commands.rs:112-128`; the CI soak covers exact bytes and both caps |
| Installer size | target < 150 MB (wasmtime + vendored OCIO + codecs make smaller dishonest — tracked per release, not gated); no runtime deps beyond installer contents |

---

## Explicit non-goals (guardrails)

- Mesh modeling/editing, sculpting — out of scope for v0.1 horizon [02: "basic everything-adjacent features diluting the core"]
- .sbsar execution and `.spp` writing — permanent legal wall (`.spp` import is ratified: read-only, clean-room, `DECISIONS.md` `[2026-10-12 23:20]`)
- Cloud/accounts/telemetry — none, ever
- macOS — later, contributor-driven
- Real-time collaboration (CRDT) — P2 research only [04]
- In-app generative AI — P2 research track, post-0.1 (plugin/provider interface only in v0.1) [04 §13]
