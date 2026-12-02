# Dogfood: two-material UDIM bake fan-out (2026-12-02)

## Finding and fix

Real-UI dogfood on `cube_2mat_ascii7400.fbx` (Body = UDIM 1001, Hilt = UDIM 1002) initially failed at `bake.run`:

- First failure mode: `ao bake, tile 1002: position map: mesh has no triangles to rasterize`.
- Environment: Xvfb `:98`, GL/llvmpipe (Vulkan requested once and refused as surface-incompatible). One earlier GL run also hit a wgpu `Could not lock adapter context` panic; subsequent runs reproduced the deterministic empty-raster bake failure instead.
- Root cause: `BakesPanel::bake_jobs` fanned every enabled set across every selected tile. For a two-material UDIM prop, the empty cross pairs (Body × 1002, Hilt × 1001) reached the baker instead of being skipped.
- Fix: `BakesPanel::raster_job_has_geometry` now filters those jobs with `umber_mesh::triangles_for_tile`. Unmapped meshes keep the old whole-mesh behavior; mapped sets bake only where their submesh has geometry. Regression test: `empty_set_tile_jobs_are_not_bakeable`.

## Verification

- `cargo clippy -p umber-app --all-targets -- -D warnings`: green.
- `cargo test -p umber-app empty_set_tile_jobs -- --nocapture`: 1 passed, 0 failed.
- `python3 scripts/scorecard.py`: README test count updated to 3,385.
- Real-UI dogfood probe: `/home/bessa/.hermes/cache/scratch/umber_dogfood_probe.py` against `target/debug/umber` on Xvfb `:98`. Result: `DOGFOOD_PROBE_PASS`, scratch `/home/bessa/.hermes/cache/scratch/umber-dogfood-2128eqwx`.
- Flow executed: project open -> mesh import -> seam-mirrored paint stroke -> save -> bake -> export -> save/reopen -> export again. `ui.inspect` after reopen reports mesh loaded, `present_tiles=[1001,1002]`, `dirty=false`.

### Paint sidecars

| File | SHA-256 | Bytes |
|---|---|---:|
| `paint/tile-1001.png` | `ab62bb757c1dd0af06300c5daa6c45010518ebedd49e0b7eba59afa6b5c5579c` | 34,995 |
| `paint/tile-1002.png` | `699f7d969930131e177063a3c8c3f35a6928ba7e165ddf4507ebe166d9ac498b` | 473,513 |

### Bake outputs (6 maps)

| Output | SHA-256 | Bytes |
|---|---|---:|
| `Body_ambient_occlusion_1001.png` | `3bb04a8f915933fcce832ad563b442310d75195bb4218ab1bfccd60ce9ffcb34` | 6,606 |
| `Body_curvature_1001.png` | `017116ba41348745cdcc2e9471e3d1a03510be93ea284302776172b7c8c08866` | 7,497 |
| `Body_thickness_1001.png` | `b9254725b1a47241b7b92502275a755de17df347cb9c2285427a45bebf647e8a` | 74,071 |
| `Body_position_1001.png` | `914cb9e98b58bb6e5c3d11ddcd0700fefe4e8c208de54904f2261a6bd12350bf` | 158,553 |
| `Body_normal_base_1001.png` | `8d7c286f15c657cd9f0c5511b0748a16aba890cf2324f949d70bff1a371be5f5` | 7,187 |
| `Hilt_ambient_occlusion_1002.png` | `3bb04a8f915933fcce832ad563b442310d75195bb4218ab1bfccd60ce9ffcb34` | 6,606 |

The two AO files are 512x512 with two colors and byte-identical on this symmetric cube fixture. That is a fixture-contrast limitation, not a failed bake: the per-set jobs completed, no empty cross pair failed, and the export hashes below are stable across reopen.

### Export hashes (identical before and after reopen)

| Output | SHA-256 | Bytes |
|---|---|---:|
| `Body_baseColor.png` | `738d2acf875a49351150878537c59579f07f02abc4ae3cf8bea1ae89cf565df6` | 13,112 |
| `Body_normal.png` | `403cfc5047d30d7c2f5c0a3fbfa8f008fb2757582e7701d13286c7b0bf5d36de` | 7,067 |
| `Hilt_baseColor_1002.png` | `80891996cb57a475ef87c15181bb746b93d125c4a277293f120de8ae1f8f0fa4` | 13,847 |
| `Hilt_normal_1002.png` | `44618edb3ddcae2e3dd8835605b54a4528e64c4b7f3f20f50148ba3f49a64128` | 8,117 |

`project.json` SHA-256 at the saved dogfood project: `513be758d12b05d7485917635fb6bbe9dc48d4b1d9cc59f73e49aabd38bb5296`. Screenshots: `after_import_paint.png`, `after_bake_export.png`, `after_reopen.png` under the scratch evidence dir. Generated repo-local `bakes/` and `export/` outputs were hashed and then removed; they are not part of the commit.

## Remaining boundary

This proves the Linux GL/llvmpipe real-UI path for the two-material UDIM dogfood. It does not prove Windows, hardware-GPU Vulkan, or the D2-D5 bake features. Those remain separate hardware/lane evidence.
