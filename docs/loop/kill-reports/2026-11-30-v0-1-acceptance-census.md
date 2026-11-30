# v0.1 acceptance census, 2026-11-30

Base: `225c942f52197a73bb36b7e03b607373faccf032` after the completion plan landed. Source order: live source and Git refs, `SPEC.md`, `docs/specs/requirements.md`, release checklist, existing run objects, then dated reports.

Evidence labels:
- **PROVEN, rerun on final tip:** implementation and prior CI/runtime evidence exist; final candidate preflight still owes a current-tip verdict.
- **OPEN, autonomous:** actionable code or runtime work remains in this campaign.
- **OPEN, physical/external:** requires a real device, a real external person, or provider-issued evidence. Automation prepares but cannot fabricate closure.
- **DEFERRED:** closed scope decision, not v0.1 neglect.

## SPEC acceptance criteria

| Criterion | Current verdict | Existing evidence | Exact remaining action |
|---|---|---|---|
| Workspace build, tests, clippy on Windows and Ubuntu | PROVEN, rerun on final tip | Application run `46275352647` on `85bc2c38` succeeded; recent targeted two-platform runs through `46336472702` succeeded | Run full final-tip application and static/GPU matrices and read every job list |
| glTF/OBJ/FBX import counts | PROVEN, rerun on final tip | Requirements §7 and Gate 0 journey cover the importers and UV assertions | Re-run importer suites on the final tip |
| 60 fps viewport, 1M triangles plus sampled 4K | OPEN, autonomous hardware measurement | RTX 3070 record has 1,002,252 triangles but the 4K set was resident and unsampled; requirements row is partial | Bind and sample the 4K set, record real-GPU P95 and raw logs |
| Stylus input-to-photon below 20 ms | OPEN, current candidate plus physical pen | Older harness record reports p95 10.08 ms and zero drops at 200 Hz | Re-run the current instrument; validate the real Windows pen path separately |
| UV seam golden stroke | PROVEN, rerun on final tip | Requirements §1 seam-aware stamping and golden-image harness are built | Re-run seam/golden suites on the final tip |
| Layer stack and per-channel blending goldens | PROVEN, rerun on final tip | Full 32-mode blend census, paint/fill/mask paths, CPU/GPU coverage | Re-run compositor and layer goldens on the final tip |
| Four export presets, formats, packing, naming | PROVEN, rerun on final tip | Requirements §6 and export suite cover presets, PNG/EXR, packing, tokens | Re-run export suite and decode outputs on the final tip |
| Bake goldens on lavapipe and WARP | PROVEN, rerun on final tip | GPU parity repair and two-platform CI `45829837272` | Re-run GPU bake goldens on the final tip |
| Deterministic project round-trip | PROVEN, rerun on final tip | `.umber` CPU-path persistence and export-after-reload tests | Re-run save/load/save and export-after-reload on both platforms |
| 100-step undo at 4K within about 2 GB | PROVEN, rerun on final tip | Dirty-rect journal, 64-entry/256 MiB envelope, exact-byte and cap soak tests | Re-run undo soak on the final tip |
| OpenPBR versus MaterialX reference renderer on fixed materials | OPEN, autonomous implementation and QA | `crates/umber-gpu/src/material.rs` and the WGSL viewport exist. No conformance-suite document or fixed-material reference-renderer comparison was found in the live tree; `docs/research/materialx-roundtrip.md` explicitly says the staged kills do not evaluate a BSDF | Build the conformance protocol and fixed material corpus, produce MaterialX reference renders, compare against Umber captures with declared tolerances, and disposition every divergence |
| OCIO display transforms and export flags | PROVEN, rerun on final tip | Real OCIO 2.5 adoption, GPU LUT tests, per-channel export metadata | Re-run real-mode LUT and export metadata tests on the final tip |
| Sandboxed WASM component | PROVEN, rerun on final tip | `umber-wasm`, plugin SDK, fuel/memory limits, sample components | Re-run plugin suites on the final tip |
| Headless CLI equals GUI bake/export | PROVEN, rerun on final tip | CLI/agent production path and shared workers; Gate 0 and export suites | Re-run CLI/GUI equality on the final tip and record output hashes |
| Tag produces Windows and Linux release artifacts | PROVEN for alpha, final release open | `v0.1.0-alpha.1` published with app/CLI archives, installers, checksums, and manifest | Dry-run final filters, tag only after all entry gates, and read back final artifacts |

## Release and platform gates

| Gate | Verdict | Exact remaining action |
|---|---|---|
| Gate 0 journey | PROVEN, rerun on final tip | Run the joined journey on the final candidate and preserve real dogfood evidence separately |
| Dogfood C2-24 | OPEN, autonomous plus external cohort | Execute current-candidate two-material dogfood, fix findings, and run two real external-artist passes required by SPEC Wave 5 |
| Windows Ink live hook | OPEN, autonomous code | Implement subclass installation, event handoff, forwarding, duplicate-install protection, and teardown |
| Wintab32 polling | OPEN, autonomous code | Implement polling, normalization, backend selection, and driver-unavailable fallback |
| Real Windows pen | OPEN, physical/external | Validate tip, inverted eraser, barrel edge, pressure, tilt, proximity, and latency on real hardware |
| Real XI2 device | OPEN, physical/external | Validate actual open/poll/valuator/hotplug behavior on a Linux tablet |
| Desktop checks 1-3 | OPEN, autonomous runtime | Execute dirty-close, kill-9 recovery, and per-set switching against the real app |
| Desktop check 4 | OPEN, physical/external | Same real Windows pen session above |
| Desktop check 5 | PROVEN, revalidate on final tip | Repeat authenticated control and bridge smoke on the final candidate |
| pt-BR quality | OPEN, autonomous corrections plus human verdict | Independent technical review, confirmed fixes, real-font checks, then human native-speaker verdict after freeze |
| Windows signing | OPEN, autonomous pipeline plus provider evidence | Implement VERSIONINFO and SignPath-ready CI; account approval and certificate issuance remain external |
| Upstream stylus/winit submissions | OPEN, dependency-driven | Reconcile existing drafts against final implementation and submit only validated necessary changes |
| Production Flatpak/AppImage publication | OPEN, final release | Pin exact tag, verify payloads, and read back publication |

## Closed scope decisions

The sole fully open parity row, custom user WGSL, is P2 and not a v0.1 blocker. Dynamic-material full sub-stacks, rendering upgrade lanes, staged `.spp` fidelity, AI inference, and broader projection/vector work remain deferred. `.spp` writing and `.sbsar` execution remain permanent walls.

## Campaign consequences

1. Add a dedicated OpenPBR conformance lane; the previous remaining-work list missed this SPEC QA criterion.
2. Keep real XI2 hardware validation separate from Windows pen validation.
3. Run stylus implementation, current-candidate dogfood, OpenPBR conformance, and signing-pipeline work as disjoint lanes where possible.
4. Do not call the project release-complete until the final-tip preflight, real dogfood, required external cohort, physical hardware evidence, and release read-backs all have actual records.
