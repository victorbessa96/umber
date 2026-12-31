# Kill brief — G1: glTF secondary UV-set fidelity

Date: 2026-12-30. Author: Razul (dragon-direct). Wave-2 absorption
(`2026-12-30-texturecraft-v074-absorption.md`, candidate N4; verdict-
correction addendum confirms a real gap + bounded additive kill). Source
idea: TextureCraft nightlies `400effcc` `5d86d52f` `0f369d9c` `e7b6f31c`
`ef2cdd37` `3abd3bfb` `80ca5c78` — keep secondary glTF UV sets with their
vertices, budget across instances, keep them out of bake/export copies,
report the layout count and the reader limit. Clean-room re-implementation.

## Problem

`crates/umber-mesh/src/gltf.rs:268` reads `reader.read_tex_coords(0)` only.
A glTF carrying multiple UV sets (TEXCOORD_0 + TEXCOORD_1, common in
game-ready assets: lightmap UVs, secondary detail UVs) silently drops every
set after the first. That is real data loss: the artist's secondary UV
layouts vanish on import with no warning and no trace in the saved project.

## Goal

Preserve secondary UV sets through import and project save/load, keep them
out of bake/export (which stay on layout 0 = `uvs`), and report how many UV
layouts a mesh carries. Additive, backward-compatible, following the proven
`triangle_materials` precedent.

## Design

1. **MeshData field** (`crates/umber-mesh/src/lib.rs:67`): add
   `#[serde(default)] pub secondary_uvs: Vec<Vec<[f32; 2]>>` — one inner vec
   per secondary UV set (TEXCOORD_1, TEXCOORD_2, …), each parallel to
   `positions`. `MeshData` already derives `Default` (empty = no secondary
   sets), so the 42 existing `MeshData { … }` literals that use
   `..Default::default()` stay valid. Document the field with the same
   "predates the field / `..Default::default()` keeps literals valid" note
   `triangle_materials` uses (lib.rs:78-85).
   - Serialization: `#[serde(default)]` so an old project (no key) loads as
     empty and re-saves byte-identically when empty. Verify whether
     `triangle_materials` writes-when-non-empty or always-writes, and match
     it exactly so the save path stays consistent.
2. **glTF reader** (`gltf.rs`): after `read_tex_coords(0)` → `uvs`, loop
   `read_tex_coords(1)`, `(2)`, … into `secondary_uvs`. Apply the reader's
   existing per-accessor validation (`validate_accessors`, `ensure_finite`)
   to each secondary set: same finite check, same length-as-positions check.
   Budget cap: refuse a mesh with more than `MAX_SECONDARY_UV_SETS` (pick 8,
   TC-style) secondary sets with a typed `ImportError`, never a panic or an
   unbounded allocation.
3. **Other importers** (fbx.rs, obj.rs, usd.rs, usdc.rs, mesh_maps.rs):
   leave `secondary_uvs` empty (Default). Only glTF carries multi-UV in v1;
   document that in each reader's module note where one exists.
4. **Bake/export stay on layout 0**: `uvs` is the paint/bake/export UV.
   `secondary_uvs` is never read by `obj.rs`/`glb.rs`/`usd.rs` export or the
   baker. No change to those files; a test proves export output is identical
   with and without `secondary_uvs` present.
5. **Reporting**: `MeshData::uv_layout_count() -> usize` (`1 +
   secondary_uvs.len()`). On a glTF import that carries secondary sets, emit
   one line through the existing notice/log pattern: "N secondary UV layout(s)
   preserved; bake and export use layout 0." Keep it to the one-summary-per-
   import shape TC uses (`de777c3b`), no per-set spam.
6. **Cage/stroke replay** (TC `3abd3bfb`): Umber paint strokes key on `uvs`
   (layout 0), so a secondary-only change cannot invalidate a stroke by
   construction. Verify and pin.

## Lock wall (the only files this kill touches)

- `crates/umber-mesh/src/lib.rs` (MeshData field + `uv_layout_count`)
- `crates/umber-mesh/src/gltf.rs` (reader loop + cap + validation)
- `crates/umber-mesh/tests/` (new/updated multi-UV glTF fixture test)
- the import notice/log site if the reporting line needs wiring (verify
  location first; likely the umber-app glTF import path or a mesh-maps
  notice) — keep it to the one-line summary.

No export (obj/glb/usd), baker, or paint-engine change (they stay on `uvs`).
No new dependencies.

## Acceptance criteria

1. A glTF fixture with TEXCOORD_0 + TEXCOORD_1 + TEXCOORD_2 imports with all
   three: `uvs` = set 0, `secondary_uvs` = [set1, set2], each parallel to
   `positions`. Pinned.
2. Save + reload of a project carrying `secondary_uvs` preserves them
   (serde round trip, and byte-identical re-save when empty). Pinned.
3. Export (glb/obj/usd) output is identical with and without `secondary_uvs`
   present (export uses layout 0 only). Pinned.
4. `uv_layout_count()` returns `1 + secondary_uvs.len()`. Pinned.
5. A secondary set gets the same finite/length validation as set 0; a
   malformed or length-mismatched secondary set is refused with a typed
   `ImportError`, never a panic. Pinned.
6. The `MAX_SECONDARY_UV_SETS` cap is enforced; an over-cap mesh is refused
   typed. Pinned.
7. All 42 `MeshData {` sites compile. If any is exhaustive (no
   `..Default::default()`), fix it (add the field or the spread) and record
   which in the report.
8. Battery: `rustfmt --edition 2021 --check` on touched files;
   `check-layers.py` GREEN; `scorecard.py --check` current; `cargo clippy
   -p umber-mesh --all-targets -- -D warnings` plus a workspace `cargo check`
   proving dependents compile unchanged; `cargo test -p umber-mesh` and
   `cargo test -p umber-export` (export-unchanged proof) under
   `flock /tmp/umber-cargo.lock`, `UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber`,
   nice 19, `CARGO_BUILD_JOBS=3` — pass at `0 failed`.

## Walls (never-do)

- No export/baker/paint change (they stay on `uvs`/layout 0).
- No new dependencies. No running the app.
- No git commit except through `dcommit` under the kill-lock.
- Zero cargo from any claw (dragon-direct: the dragon owns the battery).
- `secondary_uvs` MUST be `#[serde(default)]` (old-project compatibility);
  never a required field.
- No entrance staging, no em-dashes in user-facing strings (speech rules).

## Report contract

`docs/loop/kill-reports/2026-12-30-g1-gltf-secondary-uv.md`: what changed
(file:line anchors), the battery verdict (exact test counts), which of the 42
construction sites needed fixing, an UNVERIFIED list, deviations with
rationale, and owed follow-ups. Gates-not-run declared if any.

## Scope correction (2026-12-30, execution scoping — OVERRIDES the "bounded" framing above)

Execution scoping proved the "bounded additive kill" framing above WRONG on
two counts.

1. **The MeshData field ripple is 127 exhaustive literals, not a
   `..Default::default()` verification.** The `triangle_materials` doc comment
   ("every existing mesh and test literal predates the field, so
   `..Default::default()` keeps them valid") is MISLEADING: the real literals
   were updated EXHAUSTIVELY when that field landed. A scan of every
   `MeshData { … }` literal finds **176 total, 127 exhaustive** (all six
   current fields listed, no `..` spread) across **7 crates** (umber-cli,
   umber-mesh, umber-paint, umber-gpu, umber-app, umber-core, umber-bake);
   only 20 use `..Default::default()`. Adding `secondary_uvs` breaks all 127.
   Most are test helpers (mechanical `secondary_uvs: Vec::new()`), but the
   PRODUCTION literals need correct values: `submesh_for_material` (lib.rs:86)
   must clone `secondary_uvs` (the full vertex arrays ride along, so a
   full-length secondary set stays consistent), and `filter_mesh_for_triangles`
   depends on its vertex handling. That is a sprawling, careful change, not a
   mechanical one.

2. **MeshParts is not a ripple-avoiding sidecar.** `MeshParts`
   (geometry_mask.rs:29) is RUNTIME-ONLY (not serialized; zero persistence
   references). It cannot hold secondary UVs that must survive project
   save/load. So the "stash it in a sidecar" escape does not exist: persisted
   secondary UVs need either the MeshData field (127-literal cost) or a new
   persisted structure (new serialization + brief, more work).

**G1 is therefore a design-heavy, sprawling kill, not bounded.** It needs a
dedicated cycle with a scope decision:

- **Path A (TC-faithful):** MeshData field + 127 literal updates (careful on
  the production literals) + gltf reader loop + validation + cap + tests +
  7-crate battery. Large but clean; secondary UVs ride the mesh through
  transforms (UDIM tiling, submesh filtering) for free.
- **Path B (avoid the ripple):** a new project-level persisted structure for
  secondary UVs keyed by mesh, leaving MeshData untouched. Smaller compile
  ripple, but new serialization, a mesh-identity design question, and the
  secondary UVs would NOT ride through mesh transforms.

**Recommendation:** Path A as a dedicated kill on a fresh cycle — the MeshData
field is the right home and the 127 updates are mostly mechanical test
additions. Path B only if the ripple is judged unacceptable. **Neither is
forced at 15.9M session tokens:** a half-landed 127-literal, 7-crate change
is worse than a clean deferred brief.

**Status:** briefed + scope-corrected. G1 stays a real gap (`gltf.rs:268`
drops secondary TEXCOORD sets — real data loss for game-ready multi-UV
assets). Ready for a dedicated cycle; default Path A on a fresh session
absent a Bessa ruling toward Path B.


## Premise collapse → FINAL VERDICT: N/A (not a gap) (2026-12-30, execution)

Execution scoping (after Bessa's GO on Path A) falsified the premise itself,
overriding both the original brief AND the scope correction above. Three
grounded findings:

1. **The mesh is NOT persisted; it is re-imported from source on open.**
   `ProjectModel` (umber-core/project.rs) stores texture sets, layers, graphs,
   materials, journal — NOT mesh geometry. `MeshData` derives only
   `Debug, Clone, Default, PartialEq` (no serde). The app holds
   `mesh_path: Option<PathBuf>` (main.rs:1912) and loads via
   `load_with_parts(&path)` (main.rs:3519) into runtime `mesh:
   Option<MeshData>` (main.rs:1906). So "preserve through project save/load"
   has no surface: the mesh is never in the save file.
2. **glTF export writes TEXCOORD_0 only** (glb.rs:108:
   `{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2}`). Secondary UVs are not
   round-tripped on export regardless of what the reader keeps.
3. **Nothing consumes secondary UVs.** Bake, paint, and export all key on
   `uvs` (layout 0). A runtime `secondary_uvs` field would be read by no one.

**Therefore there is no data loss.** The user's source glTF retains its
secondary UV sets intact on disk; Umber simply does not load data it never
uses. TC keeps them for engine-side round-trip; Umber's export is
TEXCOORD_0-only and its focus is texture painting on layout 0, so it does not
round-trip them anyway. Retaining them in Umber's runtime `MeshData` would be
dead data costing 127 exhaustive-literal edits across 7 crates plus an
exporter change, for zero runtime value.

**G1 closes as N/A — not a gap in Umber's architecture.** The "real data loss
for game-ready multi-UV assets" framing was an artifact of comparing TC's
feature surface without weighing Umber's re-import + TEXCOORD_0-export model.
No kill. Do not re-attempt Path A or B.

This is the honest terminal verdict. Bessa approved Path A on the earlier
(bounded) scoping; executing it would have been building dead code on a
falsified premise, which the no-fabrication / correctness-over-comfort
discipline forbids.
