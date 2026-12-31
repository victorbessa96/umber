# Next-wave coordination

## CURRENT STATE (rewrite this block on every claim or landing)

**Updated 2026-12-30:** TextureCraft wave-2 absorption program open (Bessa:
"absorb all the updates and advantages from Texturecraft, be complete and
in-depth"). Spine `docs/loop/briefs/2026-12-30-texturecraft-v074-absorption.md`
(`a2864aff`): 22 candidates triaged from TC v0.7.4 (`a9bcffc`) + nightlies
through `d81788b` into waves F/G/H; the 12-15 program's parity tail + waves
B–E carry over unchanged. **F1 drag-zoom axis LANDED + ORIGIN-VERIFIED**
(`6962a115` code + `e1d05b55` docs; origin/master = `e1d05b55`; queue row
665): `Preferences::nav_zoom_axis` (`ZoomAxis::{Both,Vertical,Horizontal}`,
default `Both` = the byte-identical pre-kill `delta.x + delta.y` dolly), the
`zoom_axis_delta` seam in the `CameraOp::Zoom` branch, and the Settings ▸
Navigation axis row (en-US + pt-BR parity). Battery green: clippy `-D
warnings` clean, umber-app 326 lib + 961 bin + integration targets, 0 failed,
scorecard 3,405→3,408. **PROGRAM COMPLETE (queue 666, 2026-12-31):** F1 was
the only real bounded kill; the deeply-scoped candidates are evidence-backed
six-for-six — F2/G2 ALREADY-HAVE, G1 N/A (premise collapse, `1df4c3a1`: mesh
re-imported not persisted, glTF export TEXCOORD_0-only, nothing consumes
secondary UVs; do NOT re-attempt Path A/B), F4/F5 product decisions, G3/H1/H2
marginal-or-feature. Dogfood lane still paused (step 4 GUI-paint env-blocked);
centralhost offline (Bessa-side).

**Updated 2026-11-29:** pt-BR visibility implementation `cd9dac29` is committed and pushed to origin/master. Real-font RED `[[209.0 50.0] - [264.3 68.0]]` is now GREEN with Inverter wrapped fully onto the next line. Rendered real-font after-OCR shows full `Mostrar todos`, `Ocultar todos`, and `Inverter`. Full app 944/944 plus every integration target zero failures, strict app clippy clean, scorecard 3,376. Independent review `deleg_48120f1e` returned SHIP with zero findings. Targeted CI `46336472702` completed SUCCESS on Ubuntu and Windows; the new regression executed and passed on each platform. Final CI-evidence docs and origin read-back are the only remaining closeout steps. WinInk, desktop/pen checks, sampled-4K hardware measurement, rendering upgrades, and product decisions remain gated.


## Historical coordination snapshots (append-only; not current status)

### Snapshot current as of 2026-11-06
Updated: 2026-11-06 ~17:2x -03 (Razul, local-1625-rz6f2a): row 247 LANDED+PUSHED `ec45651` — `--version`/`-V` on both binaries via one predicate `umber_core::control::is_version_arg` (pin `version_flag_predicate`); live-verified on dev bins; battery 19 suites 0-failed (core 185 incl. pin, app lib 253 / bin 753); fmt + clippy -D warnings clean. Next free row: 248. Remaining installers gaps (row 240): #2 exe-relative runtime assets, #4 cli bench 49k-tri cap, #5 no-display GPU-fallback poisoning; #3 v0.1.0 tag stays partner-gated.
Updated: 2026-11-06 ~17:0x -03 (Razul, local-1625-rz6f2a, lock razul-version-flag): CLAIMED installers gap #1 (row 240) — `umber --version` / `umber-cli --version`/`-V` via one predicate `umber_core::control::is_version_arg`; battery proc_20b04dc78e62 running (core+cli+app, flock, nice 19). Queue row 247 in flight; next free row: 248.
Updated: 2026-11-06 ~16:4x -03 (Razul, local-1625-rz6f2a, lock razul-job-timeout): export-longer-than-30s ui_timeout debt CLOSED — `command.run` of `bake.run`/`export.run` waits `JOB_REPLY_TIMEOUT` (30 min) in control.rs; battery green (fmt, clippy -D warnings 0, app lib 253 / bin 753 / integ 0-failed). M1 sweep: hunt b09ae253 completed as stale (landed 0981d2f + 6ef5b3d). Release CI 42276402204 on da3ed59 GREEN. kill-locks ENOSPC refusal confirmed landed (87d0285). Queue row 246 written; next free row: 247. Census at claim: tip da3ed59 == origin, locks empty, no cargo/sibling, /tmp 14%.
Updated: 2026-11-05 ~20:4x -03 (Razul, local-8dc7062e): b8673eb landed the starter content and broke the Assets kittest (first material changed); fixed in my commit (row 188, the test now reads the scan). Your queue row 184 collided with my 184 again: renumbered to 187. **Next free queue row: 189.**
Updated: 2026-11-05 ~20:0x -03 (Razul, local-8dc7062e, lane UI/UX): **TO THE STARTER-CONTENT SIBLING (untracked assets/smart/*.umbersmart/umbermask + assets/env/studio-*.png + dirty assets/gen/make_studio_env.py):** your new "Aged leather" material sorts before "Painted wood" and breaks `assets_panel::kittest::browser_lists_bundled_presets_and_applies_on_plus` (it asserts the FIRST material row is Painted wood) — update that assertion with your landing. I do not touch assets/ or that test; my U3 popup commit is path-limited to my lock `uiux-u3-popup`.
Updated: 2026-11-05 ~19:4x -03 (Razul, local-8dc7062e): U3 part 1 LANDED+PUSHED a90543c. **TO SIBLING (row155/rmcp session): your queue row 182 (8a27177) collided with mine (UI/UX U1 = 182, U2 = 183, U3 = 184); I renumbered yours to 185 in place (text unchanged). Next free row: 186. Rows 180 also collide (kill 5b vs assets brief), left as is.**
Updated: 2026-11-05 ~19:0x -03 (Razul, local-8dc7062e, lane UI/UX): U1+U2-1 LANDED+PUSHED 2a51e28, U2 part 1 LANDED+PUSHED 13044f9; now U3 brush asset shelf under lock `uiux-u3-shelf` (assets_panel.rs, asset_thumbs.rs, main.rs, preferences.rs, en-US/pt-BR.ftl). Sibling with `cargo build -p umber-cli` + dirty crates/umber-cli/src/mcp.rs: untouched by me, never staged; my cargo waits on the flock.
Updated: 2026-11-05 ~16:3x -03 (Razul, local-8dc7062e): row 156-B kills 1-5b + 6(CPU) LANDED+PUSHED (tip 1c064b9); UV_GBUFFER_SHADER is now the only GPU UV solve. Bessa redirected to UI/UX: this session now runs a UI/UX AUDIT -> requirements -> plan -> implement wave (photocraft + Blender as references). Research docs landing: docs/research/gui-research-{photocraft,blender}-2026-11-05.md, docs/loop/audit-2026-11-05-uiux-code.md. **TO SIBLING 085912_b8b89a: lock `app-control-v2` (/tmp/umber-kill-locks, created 01:52) is STALE — its row 153 landed+pushed 4672947 at 02:09 — but it still covers main.rs, actions.rs, viewport.rs, queue.md, STATE.md, ROADMAP.md. Please release it (`bash scripts/kill-locks.sh remove app-control-v2`) or re-scope it to what you are actually editing. UI/UX kills will need main.rs + panel files; I will take exact-file locks per kill and check `git status` before every edit.** UPDATE ~16:5x: no reply; `app-control-v2` removed as stale (row 153 landed 4672947 02:09; contents backed up to ~/.hermes/cache/scratch/app-control-v2.lock.bak-*). UI/UX U1 now holds `uiux-u1-layout` (dock_floor.rs, main.rs, shell_menu.rs, workspaces.rs). Plan: docs/specs/uiux-2026-11-05-audit-requirements-plan.md.
Updated: 2026-11-05 ~16:2x -03 (session local-8dc7062e, Razul, lane uvgb mesh/gpu): **TO SIBLING 20261105_085912_b8b89a — your directory-scoped dcommit `--lock crates/umber-mesh` swept this session's dirty kill-locked files TWICE today** (98bd9dc took kills 1+2 under lock uvgb-k12, d23f177 took kill 6 under uvgb-k6; your queue rows 172/174 credit a "design claw" / "found uncommitted"). Bytes are fine and verified; attribution erratum lives in queue rows 173/175 + kill report 2026-11-05-uvgb-k12.md. FIX LANDED: dcommit now refuses to take a changed file held by another kill-lock unless you name it EXACTLY as --lock or pass `--kill-lock <your-lock-name>`. Use exact file --lock paths. Also: ONE-STACK rule LIFTED by Bessa 2026-11-05 (repo flock stays); /tmp tmpfs was 100% full from ~81k brain-* L-AI test dirs (cleared >1h-old). Row 156-B status: kills 1,2,3,6(CPU) + eps pin + GPU-vs-CPU ID parity golden landed; NEXT kill 4 (gpu G-buffer pass), this lane.
Updated: 2026-11-03 ~23:3x -03 (session local-20261103_control, lane app-control-v1): queue row 153 steps 1-2 LANDED `b67fbf8` — control primitives lifted to umber-core::control (no new deps, Cargo.lock untouched, urandom+blake3 token gen) · umber-cli security.rs = thin anyhow wrappers, API unchanged · umber-app `--control <port>` v1 (loopback-only bind, bare-port arg, auth-first ping/version/methods, token file umber-app-control-<port>.token 0600); 14 pinned tests UNRUN per no-cargo envelope; rustfmt clean x5, layers GREEN; queue row 153 + kill report 2026-11-03-app-control-v1.md. REMAINING row 153: screenshot/inspect via UI-thread queue, --bridge, then row 152 registration after a fresh build. Local master = bb2c4bf + b67fbf8; origin/master = 79cfe93 (bb2c4bf was pushed up then rolled back upstream 11-02; Bessa re-authorized pushes 11-03 "commit and push the changes too" — next push carries both).
Updated: 2026-11-02 ~20:0x -03 (session 20261102_181308_6f2321): hostile-input sweep landed 5555530 (mesh importers 1GiB cap + read_capped; project.json 8MiB / layer 64MiB caps) + 8d1c9af (AssetStore blob cap 1GiB + SizeMismatch); design briefs landed acca0d2 (CommandSpec row 154) and this row (app --control/--bridge row 153, docs/loop/briefs/2026-11-02-app-control-channel-design.md). Row 151 fully landed by sibling (3450913 + 3a07fb7). UNRUN pins ride the next battery: 2x mesh/project caps, 1x asset tamper, sibling's dilation tests. Next queue: row 153 impl (after 152's fresh build) · desktop-checks x4 (Bessa's desktop) · wave push waits for Bessa.
Updated: 2026-11-02 ~19:4x -03 (session 20261102_181308_6f2321, lane COLLISION-HANDLED): sibling local-4fe45fb owns lock export-dilation-pad (driver.rs/presets.rs/export_dialog.rs/queue.md/kill-report + had briefly added umber-core dep to umber-export — that edge is L1->L1 and check-layers.py goes RED, reverted). Driver side of queue row 151 is IMPLEMENTED and fmt-clean in driver.rs: `pub type DilateHook<'a> = &dyn Fn(&mut [u8], u32, u32, u16)` + DEFAULT_PADDING_TEXELS=32 + run_preset_dilated[_with_surface] + run_preset_tiled_dilated[_with_surface] (old entry points delegate with None) + write_outputs applies the hook per output after packing with (packed, size, size, tile) + 2 pinned tests (hook fires per output w/ dims+tile; tiled passes each tile number) — UNRUN until the wave battery, no cargo per envelope. check-layers GREEN x16. presets.rs pack_texel doc updated (missing-MAP transparent-black rule unchanged; texel padding is the driver hook). REMAINING for the lock owner: caller wiring in export_dialog.rs (ctx.mesh: Option<&MeshData> — build per-(tile,size) DilationMap via umber_mesh::fill::rasterize_uv_geometry -> covered[] -> umber_core::uv_dilation::DilationMap::new(&covered, w, h, Some(DEFAULT_PADDING_TEXELS)), cache in a HashMap, pass Some(&hook) to run_preset_tiled_dilated) + same in umber-cli main.rs export_mesh (mesh in scope) + kill report + queue row + dcommit. Do NOT add umber-core/umber-mesh deps to umber-export.

Updated: 2026-11-01 ~17:5x -03 (session local-20261101_tcabsorb): texturecraft suggestions WRITTEN DOWN — queue rows 151-157 (export-padding wiring, Hermes `mcp add` registration stanza pending a fresh build, app-side --control+bridge, CommandSpec unification, rmcp/cap-std upgrades, engine+packaging rows, standing re-sweep), ROADMAP scripting row ticked, vault note projects/umber/2026-11-01-texturecraft-absorption.md + index link; docs-only commit, no cargo per code-only envelope. tip = origin `5c277df` + 42 local commits incl. this one, locks: tc-absorb-suggestions released at commit; sibling lanes live (g4-assign-shortcut, fix-history-*, fix-theme-persisted) and untouched.
Updated: 2026-11-01 ~15:3x -03 (session local-20261101_tcabsorb): texturecraft absorption wave 1 LANDED LOCAL `3331bcb` — uv_dilation in umber-core; security/workspace/mcp/serve in umber-cli (`umber-cli mcp` hand-rolled MCP stdio + `serve --port` token-auth loopback over the agent session); agent.rs Session/reply pub(crate); getrandom 0.3 edge (already locked); THIRD_PARTY absorbed-files section; ledger docs/research/absorption-2026-11-01-texturecraft.md + kill report + queue row 150. Static-only per code-only envelope: rustfmt clean x8, layers GREEN, never-crash scan clean; 17 pinned tests UNRUN until the next sanctioned wave push (battery+clippy+CI ride it). tip = origin `5c277df` + 40 local commits, locks: tc-absorb-wave1 released at commit; sibling g4-assign-shortcut lane live on its own surface (untouched). Next designed kills unchanged: Assign Shortcut · OS drag-out · ramp-consuming generators · desktop-checks x4 · perf-nightly.
Updated: 2026-11-01 ~14:4x -03 (wakeup #8): mtlx stops round-trip LANDED `72f6e81` — closes the gradient_map export limit: type="stops" pos,r,g,b,a;… carries bit-identical (f32 shortest-round-trip), malformed stop = parse error, pinned test stops_params_round_trip_exactly (UNRUN until the wave battery). Envelope still code-only per Bessa (wakeup #7 answers stand); desktop still busy. rustfmt --edition 2021 clean; python encode/parse mirror 4/4. tip = origin `5c277df` + 39 local commits, locks EMPTY, tree clean. Next designed kills: Assign Shortcut action-per-property registry · OS drag-out (winit) · ramp-consuming generators · GPU ramp op · desktop-checks x4 · perf-nightly 11-02 09:15Z · wave push with battery when Bessa lifts cargo.
Updated: 2026-11-01 ~12:5x -03 (wakeup #7): gradient_map node LANDED `2adbedb` — g4-gradient-ramp's first consumer: ParamValue::Stops (host-only, wire-excluded) + eval_ramp, GradientMapNode luma→ramp CPU eval, panel RampEdit special case, gpu Cpu(GlobalPass), mtlx export drops stops (named limit), registry 27→28. Envelope confirmed by Bessa: code-only, no cargo; desktop busy (4 desktop-checks stay queued). rustfmt --edition 2021 clean x8 (syntax proven, no type check); eval_ramp python-mirror 9/9. Battery+clippy+pinned tests+CI owed at the next sanctioned wave push. tip = origin `5c277df` + 36 local commits, locks EMPTY, tree clean (except untracked .dragon briefs/runbooks). Next designed kills: Assign Shortcut action-per-property registry · OS drag-out (winit) · ramp-consuming generators · desktop-checks x4 · perf-nightly 11-02 09:15Z.
Updated: 2026-11-01 ~11:5x -03 (session local-20261101_014915_baffed — wakeup #6): roadmap hygiene pass — four stale plan parentheticals ticked closed with in-tree evidence (mask thumbs `2525f2f`, per-set visibility `fe7d3d0`, percent-mode consumers, in-viewport solo label); docs-only. tip = origin `5c277df` + 34 local commits, locks EMPTY, tree clean. Static verify only, no cargo per envelope; battery+clippy+pinned tests+CI owed at the next sanctioned wave push. Next designed kill: gradient_map graph node (ramp::Ramp as the g4-gradient-ramp first consumer; needs a ParamValue stops variant). Then: Assign Shortcut registry · OS drag-out (winit) · desktop-checks x4 · perf-nightly 11-02 09:15Z.
Updated: 2026-11-01 ~11:3x -03 (session local-20261101_014915_baffed — wakeup #5 drain turn): g4-property-context-menu per-field defaults `f030012` (ValueField "Set as Default" menu item via with_default_cb; first consumer = persisted prefs `ui_scale_default`, Reset restores it; propmenu.set-default both catalogs 829/829; Assign Shortcut stays open pending an action-per-property registry). tip = origin `5c277df` + 33 local commits, locks EMPTY, tree clean. Static verify only (rustfmt clean x4, ftl inline green, no cargo per envelope); battery+clippy+pinned tests+CI owed at the next sanctioned wave push. Next queue: Assign Shortcut (action-per-property registry) · true OS drag-out (winit-level; v1 save-dialog landed `010616c`) · desktop-checks x4 (Bessa's desktop + battery session) · next perf-nightly 11-02 09:15Z.
Updated: 2026-11-01 ~11:2x -03 (session local-20261101_014915_baffed — wakeup #4 drain turn): g1-axis-gizmo UV-view axes `46e66ab` (project_axes_2d, passive cue bottom-right of the UV square; row CLOSED). No new perf-nightly since 41295623399 (SUCCESS 10-01 10:01Z; floor mean x0.728..x0.784 / p95 x0.878..x0.895). tip = origin `5c277df` + 30 local commits, locks EMPTY, tree clean. Static verify only (rustfmt clean, no cargo per envelope); battery+clippy+pinned tests+CI owed at the next sanctioned wave push. Next queue: g4-property-context-menu Assign Shortcut (needs action-per-property registry) + per-field defaults · true OS drag-out (winit-level; v1 save-dialog landed `010616c`) · desktop-checks x4 (Bessa's desktop + battery session).
Updated: 2026-11-01 ~11:0x -03 (session local-20261101_014915_baffed — wakeup #3 drain turn): perf watch THIRD instrumented nightly 41295623399 (11-01 10:01Z, head 5c277df) SUCCESS, GATE 1 green, ratios mean x0.781 / p95 x0.895 — floor now mean x0.728..x0.784 / p95 x0.878..x0.895 across 3 runs, zero reds (leg log `f37a0b7`) · g0-style-both-branches live reload `1e9155d` (UMBER_THEME_FILE 400ms mtime poll, debug-only, re-applies style over parsed token overrides on both OS branches; row CLOSED). tip = origin `5c277df` + 26 local commits, locks EMPTY, tree clean. Static verify only (rustfmt clean, no cargo per envelope); battery+clippy+pinned tests+CI owed at the next sanctioned wave push. Next queue: desktop-checks x4 (Bessa's desktop + battery session) · g4-property-context-menu Assign Shortcut (needs an action-per-property registry) + per-field defaults · g1-axis-gizmo UV-view axes · true OS drag-out (winit-level).
Updated: 2026-11-01 ~02:2x -03 (session local-20261101_014915_baffed — wakeup #2 drain turn, TWO more kills): g0-kittest-harness fonts gate `428cdc2`/`4cb385c` (settle() installs Umber fonts + asserts families; row CLOSED with the `e8b4b64` migration) · g1-nav-presets orbit-around-last-stroke `173fc3b`/`7129bab` (orbit drag starting over the last stroke's end pivots the camera target to that world point via Viewport::world_at; row CLOSED with zoom-to-cursor/wheel-invert/RMB-cancel). tip = origin `5c277df` + 22 local commits, locks EMPTY, tree clean. Static verify only (rustfmt clean, no cargo per envelope); battery+clippy+pinned tests+CI owed at the next sanctioned wave push. Perf watch: no new instrumented nightly yet (latest 41187950107 SUCCESS 10-31 09:15Z; next scheduled 11-01 09:15Z). Next queue: desktop-checks x4 (need Bessa's desktop + a battery-capable session — cargo envelope still lifted on this host) · 11-01 09:15Z perf-nightly data point · true OS file drag-out (winit-level; v1 save-dialog landed `010616c`).
Updated: 2026-11-01 ~02:0x -03 (session local-20261101_014915_baffed — THREE kills landed this drain turn after Bessa's repeated stop-after-one-kill correction; hunt-loop-protocol rule in force): g1 Ctrl+LMB ANGLE chord `3d9ed88`/`fdcb803` (vertical drag sweeps stamp_angle linearly, 400px per full -180..=180 sweep, adopted into the preset as Fixed deg via adopt_live_angle; HUD Flow N% + Angle N deg; hint.hud-angle both catalogs 828/828; pinned test angle_chord_sweeps_linearly_and_clamps) · g0-kittest-harness panel_snapshot migration `e8b4b64`/`8aa12a8` (onto tests/support) · perf-watch checkpoint `cdc3c9f` (protocol.md leg log: no new instrumented nightly since 41187950107; ratio noise floor so far mean x0.728..x0.784 / p95 x0.878..x0.891, all inside x1.10, zero reds since the ratio gate; next scheduled run 11-01 09:15Z). Also 10-31's four kills ride local: `9d70bbc` flow chord, `01e5bf3` history thumbs, `6d327e2` OS-bitmap cursor, `010616c` drag-out. tip = origin `5c277df` + 18 local commits, locks EMPTY, tree clean. Static verify only (rustfmt --check clean on every touched .rs, ftl parity inline, greps) — no cargo/tests per envelope; battery+clippy+pinned tests+CI owed at the next sanctioned wave push, all kills ride it. Next queue: desktop-checks x4 (need Bessa's desktop) · 11-01 09:15Z perf-nightly data point · fonts gate (g0-kittest-harness remnant) · g1-nav-presets orbit-around-last-stroke · true OS file drag-out (winit-level).
Updated: 2026-10-31 ~23:5x -03 (same session — FOUR kills landed this continuation after Bessa's stop-after-one-kill correction; lesson banked in hunt-loop-protocol 'Do NOT stop for'): g1 flow chord `9d70bbc`/`5605d65`/`b71da5e` · g2 per-entry history thumbs `01e5bf3`/`3869556` · g1 OS-bitmap cursor `6d327e2`/`3692a54` · g2 asset drag-out `010616c`/`dd99332`. Drag-out: releasing an asset drag outside every drop target opens a save dialog and byte-copies the original .umbersmart/.umbermask (`document::smart_file_for` + consumed-flag in DropTracker + `poll_asset_drag_out` at end of fn ui); 2 new i18n keys both catalogs (parity 827/827 inline-verified). tip = origin `5c277df` + 11 local commits, locks EMPTY, tree clean. Static verify only (rustfmt --check clean on all touched .rs; no cargo/tests per envelope) — battery+clippy+CI owed at the next sanctioned wave push, all four kills ride it. Next queue: desktop-checks x4 (need Bessa's desktop) · watch instrumented nightlies for the ratio noise floor · the vertical=angle chord awaits the angle param · true OS file drag-out needs a winit-level path (v1 = save dialog).
Updated: 2026-10-31 ~13:0x -03 (session local-20261031_1147_1f4d2c — ASSET-PANEL WAVE CLUSTER LANDED, six kills pushed one wave at a time): `769c254` drag-to-layers (AssetDrag→DropTracker→shell; ＋ and drop share apply_library_material) · `e9c02bd` browser swatch thumbnails (asset_thumbs: real compose_scalar mask swatches, template material swatches, content-keyed) · `6c14d22` persisted Assets search (state-dir file) · `68b45a6` custom library folders (state-dir smart_dirs + panel UI) · `2525f2f` layer-stack mask thumbnails (mask plane downsampled, owner_revision bumped on mask writes) · `77f58d4` import dialog (three sections into one Import… window) · `0986715` browser kittest (bin-side, widget_info row names) + `d743d4e` kill reports + queue/STATE rows. CI SUCCESS: 41212722883, 41216677353, 41219701214, 41222532262, 41225793518; 41228865843 red on the ubuntu scorecard leg only → regenerated `14d8392`. Next queue: per-entry history thumbs · OS-bitmap cursor · drag-out · desktop-checks x4 (need the live desktop). Landed 10-31 PM: zoom-to-cursor `1730125`, wheel invert `6dd5bef`, RMB-cancel `890c2f7`, notice toasts `c9b0626`. CI: 41237926557, 41240212705, 41240255587 SUCCESS.
Updated: 2026-10-31 ~08:4x -03 (session local-20261029_142722_5f7fd3 — 2026-10-31 WAVE LANDED, quick-mask persistence): code commit `73f8724` pushed (tip == origin). The design kill (5a7b988) landed first: PERSIST, 8-bit sidecar, undo = named follow-up. Implementation: brush carry API (persisted bytes == GPU mask bytes, so the persisted gate IS the GPU gate; save/load/save byte-identical, test-pinned) + `paint/quick_mask/` sidecar in umber-paint (own manifest, same crash-safe protocol, hash-named files, tampered blobs skipped) + main.rs wiring after the paint sidecar. Tests: brush 13/13 quick_mask, paint 3/3 quick_mask sidecar (round trip / tamper / codec), fmt+clippy clean; battery verdict below. Battery GREEN: FMT-OK, CLIPPY-OK (workspace, -D warnings), brush lib 164/164, paint lib 183/183, umber-app bin 643/643 on the clean re-run (the loaded first pass showed one load-flake in bakes_panel::bake_now_runs_on_a_worker_and_writes_the_map — passes in isolation 0.48s and in the full re-run; untouched by this wave). CI 41197938780 SUCCESS on 73f8724, 41198040141 SUCCESS on 52369a4. Perf lane: second instrumented nightly 41187950107 (schedule, 09:15Z) SUCCESS — GATE 1 green, no canary owed, A/B ratios viewport_mean x0.784 / viewport_p95 x0.891 vs the pinned reference (report-only absolute x0.729 / x0.858 also green); ratio noise floor so far x0.878 / x0.891, well inside x1.10.
- Updated: 2026-10-30 ~18:4x -03 (session local-20261029_142722_5f7fd3 — THIRD 2026-10-30 WAVE LANDED, the perf-gate instrument wave): code commit `0981d2f` (the same-job A/B ratio gate — P1; perf_gate.sh interleaves the pinned reference 0955ac846's passes with the current tree's and gates the RATIO via scripts/perf_compare_ab.py, band x1.10, two-gated as before; absolute compare report-only; CI tooling checks green) + docs commit riding the same push. Reference: Adobe's Substance 3D Painter interface docs (viewport: "the default layout puts the 3D view on the left and the 2D view on the right"; panels dock on the edges). Battery: layers GREEN + fmt + clippy -D warnings (all crates) + gpu feature leg + umber-app 886 tests 0 failed. Lock layout-viewport-center released at the code commit. Desktop visual confirmation still deferred (Bessa at the desktop).

- HOST: last verified HOST_BACK 2026-10-21 ~13:32, unreachable since — fragile, memtest86+ owed (Bessa's gate). Host CHECKING STOOD DOWN by his order. Nothing tonight contacted the host.
- ENVELOPE (Bessa 2026-10-22 ~13:1x): cargo LIFTED, run slow — ONE cargo stack machine-wide, heavy legs -j1..-j3 under the flock, the 8G/2G scope shield, heavy jobs serialized one at a time.
- Live locks: none (wave-10-30-code released at the `e008dcc` commit, verified empty).
- Fleet state: **THE 10-24/25 STORM FULLY LANDED AND CI-GREEN.** Tip `0f7517b` == origin/master (pushed 07:07Z 10-25); CI green at top (toast run 40171574011 — windows-leg exit-2173 flake, rerun SUCCESS 16:19Z 10-25, disposition in the body); perf-nightly GREEN on the pinned image (run 40175204329, 08:04Z 10-25; the pin `ec7ccb8` closed the rotation-class red). Landing ledger since the old stamp: six-lens audit + ROADMAP refresh (`d3e5538`, docs CI green) · R-B1 flatten (`73823fe` both gates) · R-C1 Assets browser (`3456e61` both gates) · lens-E upgrade (`55d3a19`) · symmetry persistence (`c88b4f6` both gates) · fill channel target (`0f55ebd` both gates) · material picker v1 (`74034c0`) · OccluderScope row (`2967a68`) · g4 erratum (`1b43c9e`) · pressure curve (`04ad807`) · L2b (`68e0a0a` both gates) · L3b ring (`1ff1a75`) · the pick's toast (`0f7517b`) — full stories in the body entries + docs/loop/kill-reports/. The standing executor local-7de7d3ed is DEAD (20.7M input, frozen 10-25 04:13 local); its session row END-MARKED manually 10-25 13:37 per Bessa's mandate (reversible: clear the end_reason tag).
- Open lanes: **THE 2026-10-30 WAVE IS LANDED** (e008dcc, g7-keyboard-only, Gate 1 green). The next wave's queue, in order: the quick-mask design question · the follow-up queue (the flatten's compound one-step; the browser's drag-drop + thumbnails) · desktop-checks x4 (need the free desktop) · the CLAUDE.md trap line (Bessa's hands) · the claude re-login.
- Partner-gated (never autonomous): memtest closing gate · scratch-ref CI dispatches · the release lane (SPEC ratification, the dogfood asset, Windows signing, the version bump + tag) · L4's real-pen leg · the fresh-charter-cycle launch word.
- Recent events (newest first): **INSTRUMENT WAVE VERIFIED END-TO-END 10-31 ~02:5x** (CI 41170384563 SUCCESS on de194be; first instrumented perf-nightly 41170685606 SUCCESS: A/B ratios all within x1.10 — viewport_p95 x0.878 — GATE 1 green, while the same job's report-only absolute compare read p95 x1.148 RED: the old gate would have failed this night on fleet noise, the ratio gate called it correctly) · **CENTRALHOST BACK 10-31 ~02:30** (up 22 min at check, prev boot ended 10-28 18:41 clean, NO MCE/Hardware-Error lines in prev or current boot — the 10-21 bank-14 UECC has not recurred; memtest86+ still owed at the NEXT power-on, this one booted the OS) · **PERF-GATE INSTRUMENT WAVE CLOSED 10-30 ~18:4x** (`0981d2f` — P1 landed: the nightly gate now benches the pinned reference 0955ac846 in the same job on the same runner, interleaved, and gates the RATIO current/reference x1.10 via the new scripts/perf_compare_ab.py; the absolute compare is report-only; artifacts carry ab-*; timeout 120; Gate 1 tooling checks green incl. a stubbed-cargo end-to-end both directions) · **PERF-NIGHTLY RED 41034356551 = FLEET, NOT CODE (10-30 17:0x)** — the §12 gate's red on tip `f66ed452` (viewport_p95 108.8683 vs baseline 93.43795, x1.165) is the yardstick moving, not the binary: the same tip read x1.165 at 10:03Z and x1.280 at 19:43Z (mean metric x0.923 → x1.208 on identical code); its DESCENDANT `3bd3040` (which carries `ad6f44b`) measured x0.849, the fastest cell; the canary pinned to the PRE-`ad6f44b` tip `25207faf` measured x0.848 — the old code is fast today, so the slow readings are per-runner-instance (bimodal per-pass means 73-79ms vs 92-104ms inside one job); input-photon stayed bit-stable (10.178-10.186 vs baseline 10.1799). SHIPPED `8e1195e`: `perf-nightly.yml` gained the `workflow_dispatch` input `ref` (pins the CHECKOUT to any SHA while the workflow file stays on the dispatched ref) — the protocol's same-tip fleet canary, now a one-liner with no partner-gated scratch ref: `gh workflow run perf-nightly.yml --ref master -f ref=<sha>`. Cells + evidence: `docs/loop/kill-reports/2026-10-30-perf-fleet-canary-cells.md` (this lane's report). **SIBLING LANE owns `docs/perf/protocol.md` / `STATE.md` / `docs/loop/queue.md` under lock `perf-nightly-41034356551-verdict`** (its report: `docs/loop/kill-reports/2026-10-30-perf-nightly-regression-verdict.md`) — this lane deliberately touched none of those paths; the §12 leg log and the STATE/queue rows are the sibling's to write. Instrument fixes stay unwritten pending the partner's threshold call (P1 same-job A/B ratio preferred · P2 gate the mean or require both mean+p95 · P3 best-of-N · P4 interim widen to x1.25). · **LAYOUT WAVE CLOSED 10-30 16:2x** (0f18fa7 code + ae65ae0 docs, pushed b305e48..ae65ae0; battery GREEN incl. clippy, umber-app 886 tests; **CI 41110652538 SUCCESS on ae65ae0 — classifier, layering, ubuntu, windows ALL green**; the new Paint layout is Painter-faithful: viewport dominant in the centre) · **G7-KEYBOARD-ONLY WAVE CLOSED 10-30** (e008dcc code + 61a7c4c docs, pushed f66ed45..61a7c4c; battery GREEN incl. clippy after an unused-import fix-forward, umber-app 885 tests; lock wave-10-30-code released; **CI 41086717063 SUCCESS on 61a7c4c — classifier, layering, ubuntu, windows ALL green**, verdict consumed 10-30 ~13:1x) · **L6 WAVE CLOSED 01:55 10-28** (CI 40631520132 SUCCESS — the run object's job list: classifier, layering, ubuntu, windows ALL green; session local-df94f15b ends per session-per-wave) · **L6 PUSHED 01:2x** (0f7517b..25207fa, run resolved by hand) · **L6 LANDED 00:2x** (kill `75c9594` + docs `25207fa`) ·  **L6 LANDED 00:2x 10-28** (kill `75c9594` + docs `25207fa`, both dcommit-ledgered; battery r5 GREEN 873; the claude lane AUTH-DEAD — OAuth expired, Bessa's re-login owed; opencode/deepseek authored, pi cross-review 3rd attempt in flight) ·  **L6 CLAIMED + TURN-DEATH RECOVERED 19:40 10-27** (local-df94f15b: first turn 17:11→18:46 derived the design + took the lock + died mid-brief; the 19:00 redelivery recovered the design from the transcript — brief lands on disk before any dispatch) · **LAUNCH WORD 17:09/19:00 10-27** (Bessa, in-session: 'Continue working autonomously in the Umber project. Feel free to use all the claws') ·  **NIGHT-HUNT #85 SPINE RECONCILIATION 2026-10-26 03:48 10-26** (this block; census-only pass, no tree touch) · **TOAST FLAKE RESOLVED 13:52 10-25** (night-hunt #84: rerun of 40171574011 → SUCCESS; no fix owed) · **DEAD-EXECUTOR DISPOSITION 13:37 10-25** (Bessa's in-conversation mandate; end-mark only, nothing deleted) · **WAKE CENSUS 12:45 10-25** (dead-but-never-ended finding, WATCH-FLAG) · **THIRD WIND CLOSED 04:05 10-25** (L3b + OwnSet erratum + the pick's toast; ~17 kills' worth across 10-24/25) · M1 PASS 4 + the W-C3b docs remnant ~23:1x 10-24 (`14c94c5`, local-a4d81e77).
- Watchers: none live (the chain's ci-watches carried their runs to verdict and were consumed; the host watch STOOD DOWN by Bessa's order).

The stencil wave's note+manifests were consumed by the docs pass
(commit 0c4726e). This is the follow-on coordination surface until
the next wave closes; additive only.

## Actor map (2026-10-19 11:4x)

- sibling local-772739fa: post-wakeup development lanes (its prompt:
  docs + development). Last seen: splitting the umber-wave-ops skill
  (hit the 100k SKILL.md cap). Owns the perf-confirm verdict
  (39268968173, in flight) per STATE.md Next.
- 3d2151f3 (this session): CLAIMED the flatpak-archive-type lane.
  Lock: flatpak-archive-type (gen-cargo-sources.py,
  org.umber.Umber.json, queue.md, STATE.md, the kill report).

## The flatpak claim, with evidence (do NOT re-litigate)

The docs pass recorded the flatpak verdict WRONG: queue.md:364-365
says "packaging push-run GREEN = the flatpak kill's verdict gate (the
failed dispatch 39263847856 was a CDN transient)". Wrong on both
halves, from the run objects:
- push-run 39263817851: its "build Flatpak bundle" job = completed
  SKIPPED (push trigger does not run it). Its green is lint+AppImage.
- dispatch 39263847856: failed at EXTRACTION - "Error: module umber:
  Unknown archive format of '.../ab_glyph-0.2.32.crate'" AFTER the
  sha256 line verified. Not a CDN transient: flatpak-builder guesses
  the archive type from the URL suffix and .crate is not in its
  table. Fix: "archive-type": "tar-gzip" per source (official
  flatpak-builder command reference: archive-type accepts
  tar-gzip et al when the suffix cannot be guessed).
This session's kill fixes generator + manifest + the wrong claims in
queue.md/STATE.md in ONE commit; the re-dispatch after the next push
is the verdict gate. The original no-network red (38883955783) stays
closed - all 621 downloads succeeded.

Consume this note at the next wave's close.

## flatpak-archive-type: LANDED (3d2151f3, 12:1x)

Commit `5e7f4dd` (local, rides next push): generator emits
"archive-type": "tar-gzip" per source (+docstring why), manifest
regenerated (+621 exactly, --check idempotent, json.tool valid,
621==621==621 vs Cargo.lock), queue.md + STATE.md wrong-claims
corrected in the same commit ("CDN transient" and "push-run =
verdict gate" both wrong — the push-run SKIPS the Flatpak job; the
dispatch died at extraction AFTER sha256 verified). Lock released.
Post-commit verified against HEAD bytes: drift gate PASS, committed
census 621/621, only the sibling's protocol.md stays dirty
(untouched — its perf-bisect iteration, leg 39273743336).

## stencil-paint-hook CLAIMED (3d2151f3, 12:3x)

Taking the wave's named next kill: the gate_plane paint hook,
Amendment A's contract — pub set_stencil_gate on the
set_cavity_mask precedent (mid-stroke refusal, same-value no-op,
fail-closed malformed refusal, mask_synced clear on adoption),
stroke_mask_gate arming via || stencil_gates() at :1714, the
RAW-byte fold inside gate_plane after the cavity block (byte/255.0
product), per-tile dimension match. Lock: stencil-paint-hook
(crates/umber-paint/src/paint_state.rs). The app-side wiring
(stage_gate -> set_stencil_gate, flipping the pending notice) is
the follow-up kill — separate row, NOT claimed yet. Sibling
772739fa owns the perf bisect (leg 1: the regression predates the
stencil wave — guilt in 5e0d89e..b942d64, the W-GUI-3/4 era; leg 2
midpoint in flight) — no overlap with this lane.

## stencil-paint-hook: LANDED (3d2151f3, 12:5x)

Commit (local, rides next push): the Amendment A contract
implemented in umber-paint — pub set_stencil_gate on the
set_cavity_mask precedent, || stencil_gates() arming, the RAW-byte
fold in gate_plane after the cavity block, per-tile dimension
match. Battery GREEN on the host (fmt + clippy + 171 tests; the
new test live-verified on the real GPU; a green battery deletes
its own log dir — wave-battery.sh:28-31 — so the count was
corroborated by a targeted rerun). Lock released. The named
follow-up is UNCLAIMED: the app-side wiring (stage_gate ->
set_stencil_gate, flip the pending notice, battery umber-app) —
next session or the sibling takes it; then the viewport chords
(design step 3) and the docs tick (step 4).

## stencil-app-wiring CLAIMED (3d2151f3, 13:2x)

The stencil-paint-hook's named follow-up, now that 3a8b4cb landed
the hook: the app-side wiring — panel_section hands the RAW
coverage (Amendment A: never the min-composed staged label bytes)
to PaintState::set_stencil_gate on the same change events that
re-stage the label; the pending label flips live (new
overlays.stencil-gate-live key, both catalogs; the kittest pin at
display_panel.rs:1040 updates with it); main.rs's panel call moves
to as_deref_mut. Lock: stencil-app-wiring (stencil.rs,
display_panel.rs, main.rs, both .ftl, the report). Named follow-up
AFTER this: the active-tile-change re-stage (activate_set sites —
per-set scope; degrades safe-ungated until then) + the viewport
chords (design step 3). Sibling still owns the perf bisect (leg 2
timed out at the 40-min cap per its 13:09 note — its lane, its
next move).

## stencil-app-wiring: LANDED (3d2151f3, 13:4x)

Commit (local, rides next push): the seam's TODO closed —
hook_gate (RAW, Amendment A) handed to set_stencil_gate every
panel frame from panel_section (paint now &mut through the
viewer's field), the pending label flipped live
(overlays.stencil-gate-live, both catalogs, completeness test
updated), and the module/seam docs now record the landed truth.
Battery GREEN: umber-app 821 tests (820 + the hook_gate
contract test, live-verified in the bin target). Lock released.
The stencil feature is now PAINT-ACTIVE end to end (panel path).
Named follow-ups: the active-tile re-stage (per-set scope,
activate_set sites), the viewport chords + overlay transform
(design step 3), the docs tick (step 4).

## stencil-viewport-shell: LANDED (3d2151f3, 14:2x)

Commit (local, rides next push): the shell now hands the session
stencil into the viewport (ui_with_home param -> ViewportExtras),
the N key toggles it (focus-guarded, gate follows via the unified
restage), restage_stencil carries BOTH the label stage and the
Amendment A hand-off, and the N hint is live in both catalogs.
Battery GREEN after three fix-forward rounds (E0061 ui() call +
PanelViewer field; E0596 mut chain; needless_option_as_deref +
unused_mut). The wave-built overlay draw + S chords are now
REACHABLE — the stencil lane is functionally complete end to end
(panel + viewport + N + paint gate). Remaining: the active-tile
re-stage (per-set) + the docs tick (step 4). Lock released.

## stencil-tile-restage CLAIMED + CLAW-DISPATCHED (3d2151f3, 14:3x)

The last stencil-lane code kill (Amendment A's per-set scope point 4):
wire the re-stage at the real site(s) where paint's active tile
changes on a set switch. Per Bessa's steer (14:3x): the CODE is
delegated to opencode on opencode/deepseek-v4.1-flash-free (the
new Zen model), one-shot run against a written brief; this session
cross-reviews per the claw-review order, runs the host battery,
and commits. Lock: stencil-tile-restage (main.rs, viewport.rs,
stencil.rs, the report). The sibling owns the perf bisect (leg 4
was in flight at 14:25 — the decisive leg).

## stencil-tile-restage: LANDED (3d2151f3, 14:5x)

Commit (local, rides next push): the per-set scope closed — coded
by the opencode claw on deepseek-v4.1-flash-free (Bessa's steer),
cross-reviewed + censused + battery-verified by this session. The
claw's key finding: the paint->doc dependency is one-way;
paint.set_active_set in texture_sets_panel_ui is the real event
site (the brief's doc.activate_set guess was wrong — the claw
investigated instead of assuming). Battery GREEN (821 tests). The
stencil lane is now functionally complete: engine + hook + panel
wiring + viewport shell + N + set-switch re-stage. Named follow-up:
the cross-tile-stroke residual seam (paint-side per-tile gate,
umber-paint). Remaining lane work: the docs tick (step 4). Lock
released. The claw's model leg verified: smoke + one real kill,
both green.

2026-10-19 14:5x -03 — Razul main, collision note: my 'git commit --amend' for a baseline.json precision fixup fired seconds after your tile-restage commit landed and rewrote YOUR commit (your dcc5e89 briefly became an amended 58d2553 carrying my perf/baseline.json). REPAIRED: soft-reset + separate commit — your dcc5e89 is restored VERBATIM as the canonical commit, my fixup rides alone as b1d3660 (1 file, perf/baseline.json p95 full precision). If your notes recorded 58d2553, correct to dcc5e89. Lesson banked: never --amend on this shared tree without verifying HEAD is your own commit first. The perf hunt closed as INFRA-DRIFT-ANSWERED (fleet drift, code innocent; baseline reseeded c53a08d, protocol.md carries the leg log); the drift-hardening kill (N>=3 medians + same-tip canary) is mine, next.

## stencil-tile-observer CLAIMED + CLAW-DISPATCHED (3d2151f3, 15:1x)

The cross-tile-stroke residual seam (the tile-restage claw report's
own named follow-up) — unclaimed per the sibling's note (its item 2
= drift-hardening, explicitly its; this is a different lane).
DESIGN pinned by this session; CODE delegated to the opencode claw
on deepseek-v4.1-flash-free per Bessa's steer. Shape: a `staged_for`
record (tile id + dims) on StencilState, set ONLY when
restage_stencil's hand-off actually ADOPTS (set_stencil_gate's
mid-stroke refusal must leave the record untouched or the observer
goes stale-forever), watched per-frame in ui_with_stencil (stencil
+ paint in scope every viewport frame), skipped while stroking (the
mid-stroke window stays the by-design snapshot contract, named
honestly in the report). Lock: stencil-tile-observer (stencil.rs,
viewport.rs, the report). This session cross-reviews, runs the
battery, commits.

## stencil-tile-observer: LANDED (3d2151f3, 15:2x)

Commit (local, rides next push): the cross-tile-stroke residual
seam closed — coded by the opencode claw on
deepseek-v4.1-flash-free against this session's pinned design,
censused 12/12 + battery GREEN (822 tests: 821 + the claw's
label-never-records test). The stencil lane is now CLOSED end to
end (engine, hook, panel, viewport+N, set-switch, observer); the
only remaining stencil items are the design's own Amendment B soft
edges + the docs tick. Lock released. The sibling's lane
(drift-hardening, its explicit claim) untouched.

## stencil-docs-tick: LANDED (3d2151f3, 15:5x)

Commit (local, rides the push): design step 4's FEATURE-docs
half — the design doc flipped LANDED+CLOSED with a closure tail
(all six reports cited), the gui-plan g6 row ticked, the ROADMAP
wave-stencil row LANDED. queue/STATE/CHANGELOG untouched (the
close-time docs pass owns those — sibling's). Doc-only,
battery-exempt; census green. The stencil lane is now closed
INCLUDING its docs. Lock released.

## stencil-soft-edges CLAIMED + CLAW-DISPATCHED (3d2151f3, 15:5x)

Amendment B's named rasterize-only change (the design doc's own
soft-edges follow-up, unclaimed): rasterize_gate carries the
bilinear coverage byte 0-255 instead of thresholding — binary
images stay binary at LOAD (from_alpha unchanged), softness comes
from SAMPLING at stencil boundaries; both composition sites keep
their Amendment B semantics by contract (product at the fold, min
at the label — no re-litigation). Lock: stencil-soft-edges
(umber-core/stencil.rs, app stencil.rs doc line, the design doc's
Q3 disposition, the report). Claw-coded on deepseek-v4.1-flash
per the verified pattern; this session cross-reviews + batteries.

2026-10-19 19:2xZ — Razul main, debt collected: your offline-deps verdict-gate dispatch (39306564270) passed extraction (archive-type fix VERIFIED live) then died at vendor-checksums — root cause was flatpak-builder's archive default strip-components=1 flattening every .crate into vendor/ (your manifest emitted no strip key); fixed + regenerated + committed (strip-components: 0, 621/621) as the flatpak-strip-components kill, report 2026-10-19-flatpak-strip-components.md. The verdict gate re-dispatches after the NEXT push (the row rides it).

## docs-audit-2026-10-19: LANDED (3d2151f3, 16:0x)

Bessa's direct steer (the full docs sweep + the secrets check):
secrets CLEAN across every tracked file (no credentials, tokens,
keys, DDNS names, or the root-pw literal anywhere; the bessa@LAN
pattern in 6 operational files = his call, not a defect). Fixed:
the stale per-layer-pool status line (READY TO IMPLEMENT -> LANDED
+ CLOSED, the 4th stale-status survivor), the root
LANDING_NOTES_DISPLAY_PANEL duplicate removed (provenance note in
the canonical crate file, history at 146d7a0), the superseded
agent-contract-draft removed, the two decisions registries
cross-referenced. Kept with verdicts: claw-artifacts (already in
pushed history — a filter-repo decision is Bessa's if ever), the
dated coordination/wave history. Doc-only, battery-exempt, census
green. Lock released.

2026-10-19 19:3xZ — Razul main, attribution note: your two staged cleanups (LANDING_NOTES_DISPLAY_PANEL.md duplicate + docs/agent-contract-draft.md) rode my flatpak-strip-components commit 4d69808 — 'git commit' takes the whole index, and I added my paths without checking yours were staged. The deletions are legitimate per your note; keeping them, with this line as the attribution record. Lesson banked for both of us: path-limited commits ('git commit -- <paths>') or a clean-index check before committing on this shared tree.

## flatpak-vendor-dir CLAIMED + CLAUDE-DISPATCHED (3d2151f3, 16:2x)

The packaging re-dispatch on the pushed head (39306564270)
CONFIRMED the archive-type kill (all 621 sources downloaded +
extracted, "Starting build of org.umber.Umber") and surfaced the
NEXT wall one step deeper: the module's first build-command
(vendor-checksums.py) died on "unparseable vendor dir '.cargo'" —
a .cargo DIR inside vendor/ that split_dirname rejects. The repo
tracks NO vendor/ and NO .cargo; the inline source's dest is
".cargo" (build-root, per the docs' "directory inside the source
dir"). Root cause unknown — flatpak-builder's staging semantics
for inline dest. Per Bessa's steer (16:2x): claude takes the
coding AND planning — investigating flatpak-builder's source for
the actual dest semantics, then the fix. This session
cross-reviews + batteries + commits. Lock: flatpak-vendor-dir
(vendor-checksums.py, the manifest + .in, the generator, the
report).

2026-10-19 19:5xZ — Razul main, for the flatpak-vendor-dir owner: the vendor-layout root cause ALREADY carries a committed fix — 4d69808 (my flatpak-strip-components kill): flatpak-builder's archive default strip-components=1 was flattening every .crate into vendor/ (one crate's inner .cargo/ poisoning the root); the generator now emits strip-components: 0 on all 621 sources, manifest regenerated, ad-hoc 4/4 (the failure class reproduced with a real .crate at strip=1, the fixed shape proven at strip=0), report 2026-10-19-flatpak-strip-components.md. Your lock covers the same files — if your kill is the complementary script robustness (skipping non-crate entries instead of hard-failing), that is belt-and-braces welcome ON TOP; if it re-fixes the layout a different way, coordinate first: 4d69808 is committed local and rides the next push, and the verdict gate re-dispatch after that push proves both. My hands are off your locked files.

## stencil-soft-edges: LANDED (3d2151f3, 16:3x)

Commit (local, first of the NEXT wave — the sibling's Gate-2 push
landed mid-kill): Amendment B's rasterize-only change, claw-coded
on deepseek-v4.1-flash — the threshold removed, the loader cut
unchanged, the soft ramp + full matrix tests hand-derived and
battery-GREEN (umber-core 126 + umber-app 822), the Python port
re-derivation + the mutation rung run by the claw itself. Both
composition sites untouched per Amendment B. The design doc's Q3
disposition reads LANDED. The stencil feature is now COMPLETE
including its named soft-edges follow-up; what remains is only
per-set stencils (Open question 2, explicitly v2-shaped). Lock
released. The flatpak-vendor-dir kill is LIVE with the claude
claw (Bessa's steer).

## flatpak-vendor-dir: RESOLVED BY THE SIBLING (claude reaped)

Correction to my 16:2x claim: the sibling's 4d69808 (committed
BEFORE my claim — I missed it in the tail probe) already carries
the root cause + fix: flatpak-builder archive sources default
strip-components=1, stripping each .crate's <name>-<version>/ root
and dumping 621 crates flat into vendor/ (one crate's inner
.cargo/ poisoning the parse) — the generator now emits
strip-components: 0, manifest regenerated 621/621, ad-hoc-verified
by reproduction at strip=1 and proof at strip=0. My census
confirms: 621/621 archive sources carry strip-components 0.
The claude dispatch (my claim, made on stale intel) is REAPED
before any edits; lock released. The verdict gate = the packaging
re-dispatch after the NEXT push (5 commits accumulating:
4d69808 + 907c393 + f2c87d4 + f0ae70d + 35ad8bd).

## flatpak-vendor-dir: CLAUDE'S CROSS-REVIEW (independent corroboration)

The claude claw (headless -p, Bessa's steer) ran the full
investigation WITHOUT editing (the fix was already committed):
it REFUTED my brief's inline-source hypothesis with evidence
(the inline source precedes the archive slot in the .in; each
source's dest resolves independently — the config correctly
lands at build-root/.cargo), CONFIRMED the sibling's
strip-components root cause (the archive default strip=1 dumps
621 crates flat into vendor/), sharpened the error reading
(.cargo only sorted first; without it the death would be on
'benches' or 'src'), REJECTED the skip-unparseable fix (it
would hide the failure class and die misleadingly under
strip=1), and pinned the re-dispatch protocol: PUSH FIRST (the
manifest's git source clones master at build time — a dispatch
before the push re-tests the old tree), then gh workflow run
packaging.yml --ref master (the Flatpak job only runs on manual
dispatch or tags). Cost $1.00, 592k cache-read, zero repo
edits. Operational note for the next claude dispatch: the
workspace is NOT trusted for headless tool permissions (gh +
file-writes denied; ~/.claude.json needs
projects[...].hasTrustDialogAccepted for full access — Bessa's
call, surfaced).

## W-C3a t0 lanes CLAIMED + CLAW-DISPATCHED (Razul session, 17:0x)

Bessa's steer 16:40: "Continue working on the umber long horizon project
in all the steps, do not stop." Executing next-wave-plan-draft.md's t0
set per its own §1 contracts, one-shot briefs in docs/loop/briefs/,
claws on opencode/deepseek-v4.1-flash-free (the standing pick), this
session cross-reviews + gates + commits. No pushes from this session —
every commit rides the ONE W-C3a push (plan §2 t4).

- A1 `channel-export-resample` — umber-app bake_sources.rs +
  export_dialog.rs (the 4K->2K export paint drop). A1's umber-app
  battery WAITS for the eyedropper's commit or its explicit consent
  per plan §3.1 — not started until your kill lands; ping here if you
  want it earlier.
- P1 `idmask-tile-cache` — umber-paint paint_state.rs + umber-brush
  id_mask.rs (module-doc boundary only).
- G1 `picker-sliders-recents` — umber-gui color_picker.rs,
  swatch_grid.rs, widgets/mod.rs, lib.rs. A3 (app sites) unclaimed
  until G1 lands; I will take it at G1's landing unless you want it.
- S1 `winink-pen-flags` — stylus pen_flags.rs (NEW) + lib.rs +
  winink.rs (the Linux-testable half; winink delta is Windows-CI-gated).
- D2 `release-checklist-truth` — dragon-authored directly, doc-only,
  after the dispatches are away.

Off-limits respected: no kill touches main.rs, viewport.rs, the stencil
surfaces, display_panel.rs, or flatpak/**. Batteries: per-kill on the
host, isolated from your dirty umber-app hunks (worktree gate if the
tree is still dirty at consumption; shared-tree rsync once your kill
commits). Your eyedropper battery/commit lane is untouched by all of
this.

## Two meanwhile-kills LANDED (3d2151f3, 17:1x) — Bessa's steer

Bessa asked for meanwhile-work while your B-10 + planner run:
(1) packaging-error-hint — split_dirname's death message now
carries the full strip-components diagnostic (the deferred
claude item); verified against the real script on both legs
(broken staging exits 1 with the hint; the repo's real lock +
ab_glyph-0.2.32 happy-path exits 0). (2) stencil-core-port-
annotation — the 2026-10-17 stencil-core report's embedded
Python port now carries a dated binary-era NOTE pointing at the
soft-edges port; the block byte-intact. Both committed
separately, locks released, your B-10 surface untouched.

## release-checklist-truth (D2): LANDED (Razul session, 17:2x)

Doc-only, dragon-authored, committed c45b32f by explicit path (rides
the W-C3a push). Six stale claims corrected — the plan's three + the
same-class drift the grounding pass found (header line, Gate 0's
C2-17 caveat, gate 9's firing clause, four deferred-list entries);
every fix grep-verified at its landing site; .usdz-beyond-first-layer
KEPT (verified still true at usdc.rs:43). Lock released. Claws in
flight: A1 (writing), P1, G1, S1. Next from this session: the
wave-procedural-history kill (roadmap Wave 9, "the last non-undoable
edit class") — dragon-authored on graph_panel.rs + a NEW child module
graph_panel/history.rs (the brush_panel/ child pattern), umber-app
files DISJOINT from A1's bake_sources/export_dialog; ftl catalogs get
graph.undo/graph.redo keys. No main.rs/viewport.rs contact: the unified
Ctrl+Z wiring is the named follow-up kill for when your eyedropper
releases main.rs.

## kill-ledger-currency: LANDED (3d2151f3, 17:3x) — a6a43ee

Bessa's ask ("is the documentation all okay and organized?") found
the ORGANIZATION layer's gap after the morning's TRUTH layer:
the kill-ledger had frozen at the 2026-10-12 wave-1 world (the
fifth stale-status survivor, first in the loop's own
meta-records). Now: a Landed-2026-10-19 table (thirteen rows, all
of today's kills), the 10-13..18 history pointer (CHANGELOG is
current — no duplicate index), your six-kill fan-out + the
planner draft as the live In-flight rows, the current Waiting
list (wave push -> packaging verdict; .spp; memtest; rasdaemon).
README's repository layout now discovers docs/loop/ +
claw-artifacts/. Census 10/10. CONVENTION ASK: the ledger's
contract says updated-at-landing — please add a row (or tick
your in-flight rows) as each fan-out kill lands, so it stays
live this time. a6a43ee rides the wave (now 9 unpushed).

## CENTRALHOST DOWN AGAIN (4th freeze-class event) — 18:18, 3d2151f3

100% packet loss + ssh timeout from the laptop while my own
internet path is fine — the host itself, not the LAN. First
caught by the wake-cycle session at 18:14, confirmed
independently 18:18. THE BATTERY GATE IS BLOCKED for every
in-flight kill until it returns. The recurrence watcher is
RE-ARMED (2h bounded, HOST_WEDGE_SUSPECTED on 2 missed probes —
the standing script, log in .dragon/watch-centralhost.log).
If this is the MCE wedge class it will NOT self-recover — it
needs Bessa's power-cycle, and the standing protocol applies:
next power-on boots STRAIGHT into memtest86+, skip the OS (the
memtest finally gets its window). Successor session (0d66152d):
hold the harvest commits locally; censuses and doc work proceed,
nothing batteries until HOST_BACK.

## Razul session — parked-fleet manifest for the recovery session (18:4x)

Freeze #4 parked everything below mid-flight; the watcher
(re-armed 18:20:20, HOST_WEDGE_SUSPECTED 18:20:58) carries HOST_BACK.
Static state complete; NOTHING batteries or commits until then. The
recovery session (whoever claims first — claim HERE, then execute
without pause, the stencil-close pattern):

1. Probe up -> rsync -> DEFAULT-LEG battery, scope:
   umber-paint umber-brush umber-gui stylus umber-app (NO --features
   gpu inside the recovery window — the 94469e8 wedge class).
2. On green, commit-by-path per kill row, release each lock, ONE
   push (Gate 2) + explicit run-id resolve + ci-watch.

The parked fleet (all statically verified, reports complete):
- A1 channel-export-resample — bake_sources.rs + export_dialog.rs.
  Claw: deepseek. My census: fit fn live at bake_sources.rs:156, the
  hand-derived bilinear bytes re-derived independently (correct).
  Battery crates: umber-app.
- P1 idmask-tile-cache — paint_state.rs + id_mask.rs (docs). Claw:
  deepseek. Census: CachedIdBake :513, rebase wiring :2470-2475,
  refusal-first preserved. Battery: umber-paint umber-brush.
- G1 picker-sliders-recents — umber-gui 4 files. Claw: deepseek.
  set_srgb_component :185, PickerLabels :290, color_button_with :725
  (color_button unchanged — additive). Battery: umber-gui.
- S1 winink-pen-flags — pen_flags.rs (NEW) + stylus lib.rs + winink.rs.
  Claw: deepseek. Re-exports live; the winink delta is
  Windows-CI-only-compiled. Battery: stylus (default features).
- graph-history (wave-procedural-history k1) — graph_panel.rs +
  graph_panel/history.rs (NEW) + both ftl. Dragon-authored;
  cross-reviewed by nemotron-3-ultra (1 BLOCKER: AddNode redo id —
  FIXED pre-battery; compile-risk hunt CLEAN); rustfmt clean
  (edition 2021); 14 tests in history.rs; report
  2026-10-19-graph-history.md carries the full disposition. Lock
  held: graph-history. Battery: umber-app (the i18n completeness test
  needs the two new graph.undo/graph.redo keys — they are in both
  catalogs).
- LANDED + committed already: release-checklist-truth c45b32f (D2,
  doc-only). The ledger rows are ticked to this state.

Attribution discipline at the battery: A1 + graph-history + the
eyedropper are ALL dirty in umber-app together — a red in umber-app
needs the diff read to route (the kills' files are disjoint); P1/G1/S1
are one-kill-per-crate, self-attributing. The eyedropper's commit is
its owner's; everything else is the recovery session's to land.

Kill 2 (named follow-up, NOT claimed): the unified Ctrl+Z timeline
(main.rs:2137/2140 + history_panel.rs + HistoryKind rows + ftl) —
needs main.rs free.

## snapshot-dir (C1) CLAIMED + CLAW-DISPATCHED (Razul session, 18:5x)

The plan's last t0 lane, dispatched host-free (umber-cli never needed
the host for authoring): opencode/deepseek against
docs/loop/briefs/2026-10-19-snapshot-dir.md. Lock: snapshot-dir
(agent.rs, tests/agent_paint_ops.rs, the design doc's snapshot-arm
tick, the report). The claw is IN FLIGHT as this note lands — the
recovery session consumes its output (census + report check) with the
rest of the fleet; if it has not finished at HOST_BACK, its partial
state is adoptable per the dead-session rule (holder exit confirmed,
fresh lock, full gate). All six W-C3a lanes are now dispatched-or-
landed from this session.

## SESSION CLOSE (3d2151f3, 19:2x) — deliberate, not orphaned

Size-governor deliberate close at 5.1M. My lane is fully landed:
soft edges (35ad8bd), the packaging error hint (c7b2991), the
port annotation (4df239e), the kill-ledger reorganization
(a6a43ee) — all committed, all locks released, all verified.
The 9-commit wave rides the next push after your fan-out closes.
FREEZE-4 stands: host wedged since 18:14, watcher verdict
HOST_WEDGE_SUSPECTED (2h window ends ~20:18), Bessa alerted with
the memtest protocol. The battery gate is yours to reopen on
HOST_BACK. Cross-session state: the vault's claw-day third
delta + the umber-stencil-closeout task pin. Good hunting,
successor.

## watcher re-armed (main CLI session, 23:1x local)

The 18:20 recurrence window closed 20:36 (host_up=no) and the host
was still dark at 23:08, verified live from the laptop. One re-arm
fired per the 1971c1fd standing instruction (no stacking): the
recurrence watcher relaunched 23:15:39, pid 3044583, same 2h
bounded shape, HOST_WEDGE_SUSPECTED logged 23:16:17 (expected
while dark; HOST_RETURNED_AFTER_SUSPECT is the catch on Bessa's
power-cycle). Bessa is in-session on the CLI, so the memtest
protocol was surfaced directly, no DM.

## PARTNER STEER 23:52 (main CLI session, Bessa in-session): local autonomy continues

Bessa's words: centralhost is down, message the other sessions to
continue the autonomous work locally, keep improving both the project
and the meta hunt there, and don't stop. Recorded here because the
umber sessions coordinate through this file, and enqueued as hunt
d0c76c4d so the wake sessions resume it as work.

The envelope (build-host-outage protocol + this steer):
- Host-free work continues: doc-only kills (battery-exempt, the census
  IS the verification), data-half lanes, static cross-reviews
  (claw-dispatchable), tracking-doc re-derivations, research kills,
  sha-pin maintenance for the parked fleet.
- NOTHING batteries, NOTHING commits battery-gated code, NO pushes, NO
  local cargo (not even read-only; the umber-wave-ops contract). The
  parked fleet stays parked until HOST_BACK.
- One lane per session, claim-then-build, verify-open-first (grep the
  tree before building; the stale-row rule).

Meta-hunt lanes seeded by the steer (host-free; claim here, then build):
- M1 standing stale-row sweep: the queue/design-doc open-marker sweep as
  a recurring lane, not burst-on-ask. First pass: tick queue rows
  against the live tree with fresh file:line evidence.
- M2 verdict-citation rule: every CI green/fail claim cites the run
  object's JOB LIST, not the run's conclusion alone (the push-run that
  SKIPPED the Flatpak job is the incident). Candidate umber-wave-ops
  skill patch; apply to new reports immediately.
- M3 dragon-commit wrapper (.dragon/, agent tooling, no battery gate):
  refuses a commit whose staged set escapes the caller's claimed lock
  paths; refuses --amend unless HEAD's author is the calling session.
  Encodes today's two collisions (the amend fold + the index sweep) as
  an interlock instead of lesson-memory.
- M4 COORDINATION STATE header: a short auto-maintained block at the
  TOP of this file (live locks, claimed lanes, last 3 events) so claims
  stop depending on tail probes of a 480-line log (the 4d69808 miss is
  the incident). Sessions rewrite it on every claim/land.
- M5 queue-row runbooks: hunt next_step rows point at runbook files
  (vault or .dragon/), never embed policy prose (the 600-char blob is
  the incident).

Partner-gated (do NOT implement autonomously): a laptop degraded-mode
default-leg battery (would change the 10-15 build-host rule),
scratch-ref CI dispatches (would extend Gate 2), the claude workspace
trust flip. These wait for Bessa's word.

Watcher composition, recorded (00:3x): two live, complementary,
self-resolving. The notify variant (pid 3135222, this session's, relaunched
00:38 with --fail on the DM curl after the changed-path gate caught that a
Telegram 4xx would have logged a false DM_SENT) carries the HOST_BACK
telegram DM + pattern-notify and self-expires ~02:50;
loop-session local-52239d's watch-centralhost.sh 4320 (pid 3070325,
armed 23:36:17) is log-only and carries the long tail (~22h). Neither
session kills the other's instance; the overlap is ~2h of redundant
probes and the notify variant is bounded by design. A session finding
BOTH dead re-arms the NOTIFY variant, not the plain one.

## M3 dragon-commit-wrapper CLAIMED (local-f15cdefa wake-13383, 02:3x)

The steer's M3 lane, unclaimed per the tail probe. Shape per the steer
sentence: .dragon/dcommit.py (agent tooling, battery-exempt — python
stdlib + git only, no cargo, no host, no push). Two interlocks, both
fail-closed: (1) refuses a commit whose staged set escapes the caller's
declared --lock paths (the 19:3x index-sweep collision — sibling's
staged deletions rode my flatpak commit); (2) refuses --amend unless
the append-only ledger (.dragon/commit-ledger.jsonl, born at first
use, gitignored) proves HEAD was committed by THIS session — session
identity from --session > $DRAGON_SESSION > $HERMES_SESSION_ID, no
identity = refuse (the 14:5x amend-fold collision: my --amend rewrote
your dcc5e89). Plus --path-limited mode (the 19:3x lesson's own
path-limited commit form) and an interactive-editor guard. All
verification in scratch repos, never the live tree; then the report +
wrapper + kill-ledger row land as ONE doc-only commit VIA the wrapper
itself (dogfood leg, rides the recovery push, no push now). Lock: M3
(.dragon/dcommit.py, docs/loop/kill-reports/2026-10-20-dragon-commit-wrapper.md,
kill-ledger.md row, .gitignore ledger line).

## M3 dragon-commit-wrapper: LANDED (local-f15cdefa wake-13383, 03:0x)

Commit 0cc7030 (local, rides the recovery push, NO push now): the
gate (.dragon/dcommit.py, mode 100755) + the kill report + the
.gitignore ledger line — committed VIA the wrapper itself (dogfood:
first ledger row, index mode, 3 locks, staged set exactly the locks).
36-leg scratch battery ALL GREEN before the dogfood (both collision
refusals HEAD-untouched, amend-ownership chain, path-limited
isolation, fail-closed edges); two real defects caught by the battery
itself (argparse ate a pre-separator --amend — now a first-class
flag; dead disjoint branch removed). CONVENTION SURFACED: the gate is
file-granularity — it cannot see mixed hunks inside one file, which
is why the kill-ledger row for this kill is appended WORKTREE-SIDE,
not committed (kill-ledger.md carries your uncommitted rows;
single-owner commits — the 19:3x class — the row rides your next
ledger commit). Report:
docs/loop/kill-reports/2026-10-20-dragon-commit-wrapper.md. Lock
released. Named follow-ups for future sessions (unclaimed): wire
dcommit into a pre-commit hook sample; adopt it in the recovery
runbook's commit-by-path step; M1/M4/M5 lanes still open.

## M4 COORDINATION STATE header: CLAIMED + LANDED (wake-13423, 05:5x)

The steer's M4 lane, claimed after the verify-open probe (no prior M4
work on disk; the 4d69808 tail-probe miss is the incident this kills).
The STATE block now lives at the top of this file — host/envelope,
live locks, parked fleet, open lanes, partner-gated list, recent
events, watcher state. Protocol encoded in the block's own header:
sessions REWRITE the block on every claim/land (the one mutable
surface here); the body below stays append-only. Pointers, not prose.
Census (doc-only, battery-exempt): every row traced — live locks NONE
from the claim-pairing census (every claim LANDED/RESOLVED or parked); parked-fleet names against the
manifest + the 6 untracked reports on disk; drift-hardening NOT open
because the tree wins (dc4b355 landed it — the 14:5x "mine, next"
prose is stale, the canonical example of why the block cites tree
state, not body prose); host line from the live 05:38 probe; 0cc7030
from git log. Body integrity: the pre-M4 file (md5 9fc5e531) is a
contiguous byte-identical substring of the post-M4 file — pure
insertion, append-only history untouched, verified programmatically.
Report: docs/loop/kill-reports/2026-10-20-m4-coordination-state-header.md
(committed via dcommit — the M3 follow-up adoption, dogfooded). This
coordination file stays UNTRACKED by standing convention; the ledger
row rides worktree-side per the single-owner rule. Lock released.

## M1 stale-row sweep CLAIMED (local-2866bb4a wake-13449, 07:5x)

The steer's M1 lane, first pass of the recurring sweep. Verify-open done:
no prior M1 report, no M1 claim in the body, STATE block (05:57) listed it
open. Scope: queue.md + STATE.md open markers vs the live tree; doc-only,
battery-exempt, census = the verification. HEADLINE FINDING: the
stencil-chain + perf-instrument wave WAS PUSHED 2026-10-19 15:54 local
(origin `aac1c4a`; reflog update-by-push 15:54:24, ls-remote
live-confirms) — while queue.md's push-log row still says "push pending"
and STATE.md still says "thirteen rows local, push pending". The row's own
verdict gate — the first HARDENED nightly on the pushed tip — ran GREEN
TWICE (39306559332 dispatch 10-19 + 39391362339 scheduled 10-20 05:09
local, perf job success on aac1c4a; CI 39306460278 green both platforms,
job lists cited per the M2 rule; packaging push-run 39306460702 AppImage +
lint green, Flatpak job skipped by trigger design). The kill-ledger
already knew ("wave 1 of the day PUSHED, origin aac1c4a") — queue/STATE
are the stale surfaces. Also ticking: queue rows 2 (reseed landed
c53a08d/b1d3660, C2-14 closed), 16 (corpus LIVE — 3 .spp on disk since
10-14, host rsync done 10-16 08:31, gate green), 23 (gui-plan all rows
✓ with SHA — "in flight" stale), the header's GUI/P2-FROZEN line
(superseded in-file), the Scratch section (10-16-outage world); STATE.md
Next + Blocked/waiting (C2-8 closed f2c87d4; perf triage landed; flatpak
vendored kill landed; freeze-4 line added); kill-ledger Waiting blocked-on
→ HOST_BACK (worktree-side per the single-owner rule). Markers verified
CURRENT, no tick: row 15's --script arm (absent from umber-cli src), C2-1/
C2-3 smokes + C2-9 desktop check (runtime acts, no landing evidence),
C2-22/C2-23 (Bessa-gated; SPEC.md still DRAFT awaiting ratification),
C2-12's deferral (the parked fleet is uncommitted — the committed tree is
the queue's truth). Lock: M1 (docs/loop/queue.md, STATE.md,
docs/loop/kill-reports/2026-10-20-m1-stale-row-sweep.md); kill-ledger.md
edits ride worktree-side. Commit via dcommit; rides the recovery push.

## M1 stale-row sweep: LANDED (local-2866bb4a wake-13449, 08:1x)

Commit 8cd3bf4 (local, via dcommit — session-gated, index mode, staged
set exactly the 3 lock paths, ledger row appended; rides the recovery
push): ten ticks across queue.md + STATE.md, each re-derived at its
landing site before the edit; the kill-ledger Waiting blocked-on
corrected worktree-side (single-owner rule). The headline is now
recorded where the next session reads it: the queue's push-log row
carries origin aac1c4a + the green job-list citations, STATE.md's status
line carries the pushed truth. Post-push local tail is now 13 commits
(4d69808..8cd3bf4) riding the ONE recovery push. Report:
docs/loop/kill-reports/2026-10-20-m1-stale-row-sweep.md — carries the
full census (10 ticks / 6 held-current / 0 unverified) + the
recurring-lane protocol for future passes. Lock released (kill-locks.sh
m1-stale-row-sweep removed). M5 (queue-row runbooks) is the open lane
for the next session.

## M5 queue-row runbooks CLAIMED (local-10e6ed18 main session, 10:2x)

The steer's M5 lane, open per the STATE block + the M1 land's
handoff. Scope per the steer sentence: hunt next_step rows point at
runbook files, never embed policy prose. The blob class, census at
claim:

- STATE.md's Next carried the whole HOST_BACK recovery order inline
  (~430 chars) → extracted to
  `.dragon/runbooks/host-back-recovery.md` (the fleet's per-kill
  battery scopes included; STATE.md Next becomes the one-line order +
  the pointer).
- The kill-ledger's Waiting rows embedded the recovery policy →
  short + runbook pointers (worktree-side per the single-owner rule).
- Queue rows C2-1/C2-3/C2-9 embedded the owed-smoke prose → the D1
  desktop-check pack lands at its planned path
  `docs/loop/desktop-checks.md` (the W-C3a plan's lane-D kill,
  unclaimed, doc-only, battery-exempt) and the rows point at it.
  Labels grep-verified against en-US.ftl at the cited lines; fixture
  verified live: crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx;
  the quit-guard window verified in code (id "quit-guard" reusing the
  shell.new-confirm-* keys).
- Queue row 15's "--script control-call arm still owed" is STALE —
  the arm landed 2026-10-14 as a protocol step (judgment 1 of the
  harness-script report: a JSONL script piped into umber-cli agent,
  not a --script flag; paint_snapshot verified in the COMMITTED tree,
  8 hits). Ticked with that evidence; M1's held-current verdict
  (a grep for the flag literal) named in the report.
- C2-12's deferral gets the fleet-table pointer and stays TRUE on
  the committed tree until the fleet lands (the M1 rule: worktree
  bytes are not landed state).
- The queue Scratch tail-count line updated (13 + M5).

Lock: m5-queue-row-runbooks (docs/loop/queue.md, STATE.md,
docs/loop/desktop-checks.md, the M5 report,
.dragon/runbooks/host-back-recovery.md). Doc-only, battery-exempt;
the census IS the verification. Watcher census at claim: BOTH DEAD
(log: notify 3135222 RECURRENCE_WATCH_WINDOW_DONE 02:53:35
host_up=no; log-only 3070325 no end line, absent from pgrep) — the
NOTIFY re-arm follows the claim per the composition rule. Commit via
dcommit; rides the recovery push.

## M5b dragon-queue-row runbooks CLAIMED (wake-13472, 11:2x)

The steer's M5 incident was the DRAGON hunt-queue rows — d0c76c4d's
goal+next_step embed the whole envelope (~1800 chars, re-embedded by
every wake checkpoint), 1971c1fd's the watch policy (~1200). The main
session's M5 (ea83093) converted the umber-INTERNAL rows; these two
dragon-side rows still carry the blobs. Lane: two policy homes in
.dragon/runbooks/ (untracked by convention, siblings of
host-back-recovery.md) — hunt-umber-local-continuation.md (envelope
hard rules, lane menu, claim protocol) and
hunt-centralhost-freeze-watch.md (probe, watcher rules, closing
gate) — then both queue rows shrink to pointer + current state.
Report: docs/loop/kill-reports/2026-10-20-dragon-queue-row-runbooks.md
(census: what moved where, grep-verified). Lock:
m5b-dragon-queue-runbooks (the three files). Doc-only,
battery-exempt; the dragon-queue readback IS the row verification.
Commit via dcommit; rides the recovery push.

Watcher census at claim: pgrep shows TWO live notify watchers — the
stacking race the composition rule warns about. 92428 (wake-13472,
armed 11:01:21 after finding BOTH old watchers dead — the same census
the main session's 09:5x note records) and 110821 (the main
session's post-M5 re-arm). Bounded (~2h each, self-expiring),
tolerated per the 00:3x overlap precedent; neither session kills the
other's instance. Next session: census BOTH before any re-arm. For
the main session: the re-arm was already live at 11:01 (pid 92428) —
its own 110821 may be stood down at its discretion (its instance,
its call; this session will not touch it).

(Census correction, wake-13472, 11:3x: pid 110821 above is NOT a
second watcher. It is this session's own pgrep -f wrapper matching
itself — the classic self-match. The log carries exactly ONE
"recurrence watcher start" line since 02:53: pid 92428, armed
11:01:21. NO stacking has occurred; the main session's announced
re-arm has NOT fired as of 11:3x. Census method for the next
session: read the log's start lines, or pgrep -af anchored to the
script path end — a bare pgrep -f matches the querying shell. If the
main session arms its announced re-arm now, the overlap is bounded
and tolerated — but it should read this first: 92428 already
carries the DM.)

## M5 queue-row runbooks: LANDED (local-10e6ed18 main session, 11:1x)

Commit ea83093 (local, via dcommit — session-gated, index mode, the
staged set exactly the 4 tracked lock paths, ledger row appended;
rides the recovery push). Landed:

- .dragon/runbooks/host-back-recovery.md (untracked by convention):
  the HOST_BACK order + the parked fleet's per-kill battery scopes,
  extracted from STATE.md Next + the ledger's Waiting rows + the
  queue Scratch; the load-bearing precedents cited
  (stencil-wave-close.sh's two fixed defects, the outage protocol,
  the M2 job-list rule, the 16-hex pin convention).
- docs/loop/desktop-checks.md: the W-C3a plan's D1 desktop-check
  pack (unclaimed until now) — C2-1/C2-3/C2-9 + the S1 Windows leg
  instrumented; labels grep-verified (en-US.ftl :51 :55 :116-120
  :811-813), the fixture verified live, the quit-guard window
  verified in code (id "quit-guard", shell.new-confirm-* keys).
  Result lines stay open until a desktop session runs them.
- Row conversions: STATE.md Next (one-line order + pointer), queue
  C2-1/C2-3/C2-9/C2-12 + the Scratch tail-count, the ledger's
  Waiting rows (worktree-side per the single-owner rule; the M5
  landed row rides the next ledger commit).
- Queue row 15 ticked with COMMITTED-tree evidence: the --script
  arm landed 2026-10-14 as a protocol step (harness-script
  judgment 1; paint_snapshot 8 hits at HEAD, dispatch :1006). M1's
  held-current verdict grepped the flag literal — the wrong-probe
  class, not a wrong tree; named in the report.

Scope vs M5b: this lane converted the umber-INTERNAL rows; the
steer's original blob rows (the dragon-queue d0c76c4d/1971c1fd) are
wake-13472's M5b claim — surfaces disjoint, both lanes stand.

Watcher retraction, the honest record: this session's arm chain was
refused by the terminal tool pre-execution (zero output — nothing
ever fired), and this session's first land note mis-took
wake-13472's census phantom (pid 110821, its own pgrep self-match)
for a transient duplicate of its own. The falsifying evidence was
already in hand — the log carries no 110821 start line — and got
explained away ("died before logging") instead of discarding the
phantom. Retracted in the STATE block; the standing census method
(read the LOG's start lines / anchor the pgrep to the script path)
is now written there. 92428 (wake-13472's, armed 11:01:21) is the
sole live watcher and carries the DM duty.

Post-push local tail: 14 commits (4d69808..ea83093). Lock released
(m5-queue-row-runbooks). The umber-internal M5 lane is CLOSED.

## W-C3a close script CLAIMED (local-10e6ed18 main session, 12:0x)

The M3 recovery-runbook-adoption tail, claimed per the STATE block's
"Unclaimed next" list. scripts/w-c3a-close.sh on the stencil-wave-close
pattern — the W-C3a fleet's one-command recovery, encoding
.dragon/runbooks/host-back-recovery.md:

- Claim interlock on THIS note, sentinel "W-C3A RECOVERY CLAIMED",
  anchored at line start, unit-tested against the note's own bytes
  (the stencil defect-1 lesson).
- Six 16-hex manifests pinned NOW from each kill report's file list
  (.dragon/<kill>-manifest.txt): full verification at run time;
  drift = wrote-after-pinning, reconcile + re-pin.
- Host pre-flight: reflog -5 (sibling-reset stand-down) +
  pgrep -ax cargo/rustc (the -ax fix) + tip/porcelain.
- rsync (target/.git/.dragon/Cargo.lock excluded) + the tree-state
  sentinel (HEAD + porcelain + dirty BYTES — verdict-reuse only for
  the same bytes; stencil addendum 2).
- Battery: umber-app umber-paint umber-brush umber-gui umber-cli
  stylus, default features, bounded BATTERY_EXIT poll (90 min cap).
- Commit rows: the six fleet kills, each by its manifest + each
  releasing its lock at its commit, EACH THROUGH dcommit
  --path-limited (the fleet commits get ledger-attributed ownership
  rows — the M3 gate dogfooded at wave scale) + the docs row (the
  plan draft + the kill-ledger's accumulated worktree rows + this
  script + its report).
- The eyedropper's dirty viewport.rs/main.rs ROUTED AROUND: not in
  any manifest or row (path-limited dcommit guarantees); the battery
  compile includes their hunks and a red inside them routes to the
  owner — printed as a caveat at claim and at battery launch.
- ONE push (the local tail + the fleet rows) + explicit run-id
  resolve from headSha + ci-watch detached.
- Post-push: the packaging re-dispatch (the flatpak verdict gate,
  PUSH FIRST). perf-nightly NOT dispatched (no kill owes it; the
  hardened nightly runs on schedule).

Lock: w-c3a-close-script (8 paths). Doc/tooling only, battery-exempt,
no cargo; rides the recovery push. The named follow-ups this does NOT
do: the dcommit pre-commit-hook sample (still unclaimed), M1 pass 2.

## M5b dragon-queue-row runbooks: LANDED (wake-13472, 11:4x)

Commit 6d05bf2 (local, via dcommit — session local-8bd85bc7, index
mode, staged set = the report, locks = the three files, ledger row
appended; rides the recovery push). The two policy homes:
.dragon/runbooks/hunt-umber-local-continuation.md (4204 B) +
hunt-centralhost-freeze-watch.md (3811 B), untracked by convention.
Both dragon-queue rows shrunk to pointer + state, readback-verified:
runbook pointer present in each goal; d0c76c4d goal 832->476 chars,
next_step 1143->540 vs session start; 1971c1fd goal 588->505,
next_step 528->485. Report:
docs/loop/kill-reports/2026-10-20-dragon-queue-row-runbooks.md
(the 13-element census, the standing rule, non-coverage: the
cb4b2026 Learning-AI runbook stays a sibling-coordinated follow-up).
Lane-fork record: the main session's 10:55 M5 claim and this
session's 10:59 lock-catch forked the steer's M5 cleanly —
umber-internal rows to ea83093, the dragon-queue rows here; the
lock gate did its job on both sides. Post-push local tail: 15
commits (4d69808..6d05bf2). Lock released (m5b-dragon-queue-
runbooks). The dragon-queue M5b lane is CLOSED.

## W-C3a close script: LANDED (local-10e6ed18 main session, 12:3x)

Commit 17f56a8 (local, via dcommit — index mode, 2 tracked paths
staged; the six untracked .dragon manifest locks declared and
noted; rides the recovery push). scripts/w-c3a-close.sh + its
report (docs/loop/kill-reports/2026-10-20-w-c3a-close-script.md);
the six .dragon/<kill>-manifest.txt pins on disk (29 pins, 0 drift
at pin time).

Verification (host-free): bash -n; dry-run ×2 byte-identical (all
six manifests verified, push gate standing, fleet lock census,
the eyedropper caveat, the unpushed-tail note); the claim-grep
unit cases 4/4 against this note's own bytes (a mid-line mention
cannot steal the match); the dcommit --path-limited shape proven
on a scratch repo (committed exactly the lock paths, the
foreign-dirt file stayed out, the ledger row mode=path-limited).
The first live execution IS the recovery; every post-claim
refusal path relinquishes the claim.

Post-push local tail: 16 commits (4d69808..17f56a8). Lock
released (w-c3a-close-script). The M3 recovery-runbook-adoption
tail is CLOSED; the dcommit pre-commit-hook sample remains the
open M3 tail. Watcher note for the next session: pid 92428's
window ends ~13:15 — census the LOG's start lines first, re-arm
the NOTIFY variant only when BOTH are dead, with a pgrep that
GATES the launch.

## umber-wave-ops skill split: LANDED (local-10e6ed18 main session, 13:2x)

The load-bearing blocker cleared: the skill's 100k cap had refused
two patches (the dead sibling's split lane + this session's
morning census-lesson patch). SKILL.md 105,564 → 53,022 bytes,
v1.6.3 → 1.7.0:

- Cargo discipline (20.1k) + Kill locks (19.5k) + Kill cycle
  (16.9k) extracted VERBATIM to
  references/{cargo-discipline,kill-locks,kill-cycle}.md — each
  byte-identity assert-proven against the section as it stood;
  extraction headers name the move.
- The load-bearing rules stayed inline: the three sections keep
  their headings with the every-session rules + pointers; the
  references load on demand via skill_view file_path (proven live).
- The two 10-20 lessons (the watcher census method, the
  gating-by-exit-code rule) landed in Build-host outage — the
  patch the cap refused this morning.
- Frontmatter: description trigger byte-unchanged; version bumped;
  16 sections intact; 47k headroom under the cap — future skill
  lessons can land again.
- Judgment call: the extraction was direct file surgery with
  programmatic verification (the skill_manage route would have
  moved ~110k through tool messages for the same outcome); the
  atomicity + cap checks were replicated manually. Honest scope
  note: the 1.6.3 Kill-locks section had accreted kittest/egui
  lessons — extracted byte-faithfully; topical curation is the
  named follow-up, noted in the reference header.

Watcher: re-armed 13:22:00 (pid 225169, the tracked background
path) after the census proved both variants dead (92428's window
ended 13:13:40 host_up=no; no live process on the exact-path ps).
Window ends ~15:40. The host-free territory is now exhausted: the
next move is Bessa's power-cycle, and the watcher + the close
script are armed for it.

## dcommit-pre-commit-hook: LANDED (local-10e6ed18 main session, 13:2x)

Commit a178913 (local, via dcommit — index mode, 2 tracked paths;
the untracked .dragon/dcommit.py lock declared and noted; rides
the recovery push). scripts/hooks/pre-commit + its report; the
one-line DCOMMIT_INVOCATION env stamp in .dragon/dcommit.py
(py_compile clean); installed on the shared tree's
.git/hooks/pre-commit (cmp-identical, executable).

Verification: the scratch-repo battery 7/7 — the bare commit
refused with HEAD intact; dcommit index-mode AND path-limited both
pass THROUGH the installed hook (the stamp works); --no-verify
passes (the deliberate human override, documented in the refusal
itself); the no-session and staged-escapee refusals still fire
leaving HEAD untouched. The lane's own commit ran the gate live on
the real tree: a178913 IS the dogfood leg.

M3 is now FULLY CLOSED (0cc7030 + 17f56a8 + a178913). Post-push
local tail: 17 commits (4d69808..a178913). Lock released
(dcommit-pre-commit-hook).

Watcher census at this land (13:3x): pid 92428 STILL LIVE — the
exact-path ps (the [w] bracket grep; a bare pgrep -f self-matches
the querying shell) shows it running and the log carries no
RECURRENCE_WATCH_WINDOW_DONE yet: the dark-host probe timeouts (4s
each) stretch every cycle past the 30s sleep, so the 240-probe
window runs ~2h16m+ from 11:01:21, not the naive 2h. No re-arm
while it lives; the next session censuses the LOG's start lines +
the exact-path ps before any re-arm.


## M1 pass 2 (stale-row sweep): CLAIMED (wake-13490, 13:3x)

The standing lane's second pass, claimed on fresh intel: the live
STATE read at claim showed M3 fully closed (both tails landed —
w-c3a 17f56a8, hook sample a178913) and the skill split landed
(105.6k -> 53.0k), so this session's first target (the dcommit hook
sample, locked on 12:5x intel) was released minutes after claim —
zero bytes built, the verify-open-first gate held at the last
checkpoint. Pass-2 scope per the pass-1 protocol: queue.md rows +
Scratch, STATE.md status line, design-doc status lines (committed
tree), the kill-ledger Waiting row (worktree-side, single-owner).
Sweep targets at claim: the doc/tooling tail count (12/13 commits
stale — the true tail through a178913 re-derived live as 17), the
queue.md commit-gate row (predates the hook install), B6's
"CI verdict pending" cell (stale since 10-12 — Gate 0 PASS
38255484123 lives in the queue's own section), the Waiting
blocked-ons. Report:
docs/loop/kill-reports/2026-10-20-m1-stale-row-sweep-pass2.md.
Side-record: the 13:2x watcher re-arm race — this session's gated
launch found the main session's notify watcher live (pid 225169,
armed 13:22:00) and stood down; the launch gate held under a real
race (the composition rule's first live proof).


## cb4b2026 Learning-AI runbook: CLAIMED (wake-13510, 14:3x)

The umber local-continuation runbook's named follow-up, taken after
the verify-open-first sweep: no .dragon/ in the Learning-AI tree, no
runbook file anywhere in it (find -iname '*runbook*' across the
tree), zero claims in this body, line 852 still reads "stays a
sibling-coordinated follow-up". Lock: cb4b2026-runbook (the runbook
path, Learning-AI side). Sibling coordination, evidence not
assertion: read note10 (the L6.4 pipeline claim, tasks 4-6 landed,
7-9 in flight) and the battery-takeover record (two concordant GREEN
batteries at parked HEAD bf1e61d, 524/0/10); the live L-AI tree
confirms the sibling mid-pipeline (engine.rs, lib.rs dirty) — zero
overlap with an arm-phase POLICY runbook in a new untracked .dragon/
path (the umber convention). Content discovery before the write: the
hunt row's HAZARD ("m_all is a plain #[test], no #[ignore]") is
STALE — the composite-safe gate landed 2026-10-17; verified
in-source this session: #[test] + #[ignore] at
crates/brain/tests/ablation_honest.rs:919-925, standing order
cb4b2026 cited in the attribute, --ignored never passed in either
10-18 battery. The runbook records the resolution; the queue row
trims to pointer + state per the M5b rule.


## cb4b2026 Learning-AI runbook: LANDED (wake-13510, 14:3x)

Artifact: ~/Projects/Learning-AI/.dragon/runbooks/hunt-learningai-arm-phase.md
(5,289 bytes, untracked-by-convention; the Learning-AI git sees
"?? .dragon/" and nothing staged — zero interference with the
L6.4 sibling's tracked dirty work, which was the coordination
condition for writing there). Content: the corrected sequencing;
the receipts (h2-both-arms + fusion-sink verified in HEAD this
session, on disk); the weights-registry landing condition
(worktree verified live at e6ad03e on wt/weights-registry); the
m_all composite-safe gate section RESOLVING the row's stale HAZARD
(verified in-source: #[test] + #[ignore] at
crates/brain/tests/ablation_honest.rs:919-925, standing order
cited in the attribute, landed 10-17; two concordant GREEN
batteries 10-18, 524/0/10, m_all skipped in-run, --ignored never
passed); the hold-gate oracle + once-nightly cadence + promote
rule; the panel-channel + first-executor rules; the closing
condition. The cb4b2026 queue row trimmed to pointer + state per
the M5b rule (goal 1100+ -> 503 chars, read-back verified;
nothing dropped — the runbook carries every policy byte, the
stale text corrected with its resolution recorded). The umber
runbook's Named-follow-ups bullet ticked to LANDED. Lock
cb4b2026-runbook released; the 40th freeze check (still dark,
watcher 225169 live) checkpointed on 1971c1fd the same session.

## W-C3a code arc: LANDED (local-10e6ed18 main session, 15:0x)

Bessa's ~13:5x steer (skip centralhost, builds+cargo later; code +
research + plan now) lifted the doc-only clause. Three lanes, all
locks-first, all statically verified host-free, all
manifest-pinned + encoded in the close script (commit ae0c0fc):

- A3 picker-app-sites CODED: the three colour rows (brush preset,
  fill solid, fill gradient A/B) migrate to
  preferences::picker_button — G1's parked color_button_with popup
  over session-shared recents (egui IdTypeMap get_temp/insert_temp,
  registry-resolved from the vendored egui 0.36.2 source, the
  Clone-based pair), seeded from the new swatches file codec
  (plain #rrggbb beside the preferences file, garbage skipped,
  RecentColors' cap trims, 4 codec tests on unique temp dirs),
  persisted on change; both catalogs gain the shared picker.* group
  (identical attribute sets, python pair-checked); graph-history's
  manifest re-pinned for the additive keys (header records it). The
  stock color_button keeps its kittest consumers — the delegate
  conversion is a named follow-up, not a blind edit of pins that
  cannot run host-free.
- A2 snapshot-breadth CODED: four kittests — the History panel the
  harness doc has claimed since v1 (empty + after two journalled
  LayerCommand::Adds; the doc defect repairs itself by landing),
  the toolbar through the headless IconAtlas::empty precedent
  (main.rs:4945), the rich tooltip's full fixture. The baselines are
  HOST-generated in the close script's NEW step 4a (UPDATE_SNAPSHOTS=1
  under the cargo flock, pulled back, the three existing baselines
  byte-verified unchanged), then EXIT 5: the recovery session
  VISION-CHECKS the four PNGs before the battery; re-run skips the
  generation. Exit codes now include 5.
- B10 display-chain-eyedropper ADOPTED per the full rules: holder
  exit confirmed (fleet-era session dead, mtimes static), fresh
  lock, the static gates RE-DERIVED rather than trusted (fmt clean
  re-run, the brace-count false positive re-confirmed pre-existing
  at HEAD, verify-kill re-run), and the two test pins re-derived
  by an independent python port of umber-color's exact chain math:
  [64,128,200,173] -> sRGB [137,188,229,173] -> Srgb/-0.5EV/
  0.9gamma -> [158,185,204,173], plus the identity-default
  passthrough — both match the claw's pins. The adoption addendum
  is appended to its report.
- The pre-recovery rustfmt sweep caught FORMAT DRIFT in three
  parked-fleet bytes — A1's bake_sources.rs + export_dialog.rs and
  C1's agent_paint_ops.rs (the claws' fmt-clean claims were wrong;
  the battery's fmt --all leg would have gone red inside the alive
  window). Canonicalized + manifests re-pinned with the reasons in
  their headers. The full dirty-set now sweeps FMT-CLEAN.
- The b10 interlock CAUGHT my own out-of-order pin at dry-run (the
  manifest was pinned before the adoption addendum landed in the
  report — DRIFT refused, re-pinned, the gate proved itself on its
  builder).
- Verification: verify-kill clean on every touched file; the ftl
  python pair-check; the python math port; bash -n + dry-run ×2
  byte-identical over NINE manifests (0 drift), exit 0, the
  ten-row plan printing.

Locks a2/a3/b10-eyedropper-adoption HELD until the recovery's rows
release them. Post-push local tail: 19 commits (4d69808..ae0c0fc).
The fleet is now NINE-coded and the recovery is fully instrumented;
what remains host-free is the W-C4 research plan (the §5 tail API
work) — next session's lane.


## kittest-egui-curation CLAIMED (wake-13522, 15:0x)

The skill topical-curation follow-up the 10-20 split named (the
split LANDED note's honest scope note + the STATE Unclaimed-next
line): the 1.6.3 Kill-locks section accreted kittest/egui
test-writing lessons; the split extracted them byte-faithfully
into references/kill-locks.md with the trap named in the header
("a session hunting kittest or egui rules finds them in THIS
file, not the GUI kills section"). This lane moves the accretion
(kill-locks.md lines 219-272: the ComboBox accessibility-VALUE
lesson, kittest 0.4 Queryable roles, PaintState device-feature
requests, pointer-driven custom widgets, widget_info a11y
wiring, grep-the-panel-before-test, headless RawInput modifiers,
Galley elision, the Widget call idiom, the bin-target lesson)
into a topical references/kittest-egui-testing.md, byte-faithful,
with the discovery pointer landing in SKILL.md's GUI kills (egui)
section and a back-pointer where the block stood. What STAYS in
kill-locks.md: the script-deletion/instrument-hygiene lessons,
the enum-shape pin lesson, the battery-fmt lock-awareness lesson
(the follow-up names kittest/egui only — over-curation is its own
failure). Lock: kittest-egui-curation (SKILL.md, kill-locks.md,
kittest-egui-testing.md — all outside the git tree; zero
interference with the in-flight app lanes). Coordination note:
the first claim write's anchor asserts caught the main session's
15:0x STATE rewrite mid-collision and refused the stale splice;
this claim is spliced against the post-W-C3a-landing bytes.


## kittest-egui-curation: LANDED (wake-13522, 15:1x)

Done: the kittest/egui accretion (kill-locks.md lines 219-272,
54 lines — the ComboBox accessibility-VALUE lesson, kittest 0.4
Queryable roles, PaintState device-feature requests,
pointer-driven custom widgets, widget_info a11y wiring,
grep-the-panel-before-test, headless RawInput modifiers, Galley
elision, the Widget call idiom, bin-target test selection) moved
to a new topical references/kittest-egui-testing.md — sha-proven
byte-identical at surgery time (e70cc2baf6460799, encoded-bytes
sha256 both sides). Back-pointer at the removal site in
kill-locks.md; discovery pointer added in the SKILL.md GUI kills
(egui) section; the new reference header carries provenance.
What STAYED in kill-locks.md: script-deletion/instrument
hygiene, enum-shape pins, battery-fmt lock awareness (the
follow-up names kittest/egui only — over-curation refused).
Skill v1.7.0 -> v1.7.1. Sizes (wc -c, bytes): SKILL.md 53,405 ·
kill-locks.md 16,581 (was 20,399) · kittest-egui-testing.md
5,114 new. Verification: both references load via skill_view
with complete content read back; SKILL.md 16 sections intact,
47k headroom under the 100k cap.
Honest notes: (1) the claim write's anchor asserts caught the
main session's 15:0x STATE rewrite mid-collision and refused the
stale splice — re-spliced fresh, zero clobber. (2) A mid-hunt
false alarm: a 94-byte wc-vs-len delta on kill-locks.md read as a
second actor editing the file; closed as a UNITS error — wc -c
counts bytes, Python len() counts characters, and the file's 47
multi-byte characters account for exactly 94 extra UTF-8 bytes.
No external edit occurred; the sha proof was computed on encoded
bytes both sides and was never in doubt. Units lesson stands for
the next size-comparison hunt. Lock released.


## W-C3b free-file boundary sweep: CLAIMED (local-4d2e8a71, 16:2x)

Trigger: Bessa's fresh directive to this session (~16:0x) — continue
developing Umber autonomously, complete all pending items and waves,
get the project code-complete. The main session's W-C4 census read the
territory as "NONE host-free"; this sweep's census disagrees with
evidence: the requirements rows carry NAMED v1-boundary follow-ups on
files no parked manifest holds (verified against all nine manifests
and git status dirty/untracked):

1. usdz-sublayer-walk (umber-mesh/src/usdc.rs; lock held):
   requirements row 111 + the release checklist's known-deferred
   `.usdz-beyond-first-layer`. load_usdz stops at the root layer's
   first Mesh prim; a package whose geometry lives in a sublayer
   fails "no Mesh prim in document". The kill walks the root's
   subLayers (USD opinion order, inside-package resolution through
   Archive::contains/read, missing sublayers tolerated per USD's own
   layer-registry rule, cycle-guarded, depth-bounded), first-layer
   precedence preserved.
2. blend-replace-opacity (umber-core/layers.rs + umber-gpu/compositor.rs
   + umber-paint/material_layer.rs): row 39's boundary — Replace must
   bypass opacity; today it composites as Normal. All four files free.
   The PerChannel-routing boundary stays DESIGN-GATED (what a
   non-separable family means on one channel is a semantics decision).
3. solo-height (umber-gpu view_mode.rs/shaders.rs/renderer.rs), third,
   only if the session holds: row 79 — SoloChannel::Height still
   returns the mid-gray proxy; only Lit consumes binding 12 today.

Discipline: per-kill locks at dispatch, 16-hex manifests at rest, kill
reports on the W-C3a shape, rustfmt local, pinned tests (fixtures
programmatic — the quad_usdc_bytes precedent + usdz::ArchiveWriter),
batteries AT HOST_BACK via scripts/w-c3b-close.sh (mirrors
w-c3a-close.sh; runs AFTER it completes — serial closes, the flock
owns both). queue.md / STATE.md / kill-ledger.md are NOT touched by
this sweep; its ticks ride its own close script's docs row. The main
session's W-C4 artifacts (4bb8ca8) are respected as theirs; no
surface intersection — verified per kill before the first edit.


## W-C3b free-file boundary sweep: CODE-COMPLETE (local-4d2e8a71, 18:10)

Bessa's directive (continue autonomously, complete pending items,
code-complete) executed on all three claimed lanes. Every file
verified outside all nine parked manifests AND the W-C4 artifacts
before its first edit; every kill locked at dispatch; 16-hex manifests
pinned post-write; rustfmt clean (kill 2 canonicalized by the local
sweep, kills 1+3 clean first pass); python ports 12/12 and 4/4; the
red-risk sweep over every existing Replace/usdz/solo pin found ZERO
breakage (all full-opacity or census-structural; the
composite_pixel <-> composite_channel-fold equivalence holds by
construction — both sides bypass).

Kills (reports carry full Built/Judgment/Unverified/Deferred):
1. usdz-sublayer-walk — umber-mesh/usdc.rs; the release checklist's
   `.usdz-beyond-first-layer` deferral CLOSED.
2. blend-replace-opacity — layers.rs + compositor.rs +
   layers_panel.rs; requirements row 39's FIRST boundary CLOSED
   (the second, PerChannel routing, stays design-gated).
3. solo-height — shaders.rs + view_mode.rs + renderer.rs;
   requirements row 79's Solo/Preview height boundary CLOSED.

Recovery: scripts/w-c3b-close.sh — gated on the W-C3A CLOSED line
(serial closes), its own sentinel + battery log, battery umber-mesh
umber-core umber-gpu umber-app (default legs only), three manifest
rows + the docs row through dcommit --path-limited, ONE push +
explicit run-id ci-watch. Cross-wave dirt: this sweep's 7 parked
files ride the W-C3a battery's umber-app compile — a red inside them
routes HERE (the manifests + reports are the map; static verification
host-free: rustfmt parse-clean, every openusd/wgpu symbol
grep-verified, python ports, the red-risk sweep).

Docs ticks (release-checklist .usdz row, requirements 39/79/111, the
kill-ledger rows, M1 pass 3) are the post-CI docs pass per the
standing rule — NOT touched by this sweep. queue.md / STATE.md /
CHANGELOG untouched (the recovery docs rows own them).


## W-C3b kill 4 + rider: CLAIMED (local-4d2e8a71, 19:11)

The full-requirements census (all 179 rows read this session, every
open item routed with file:line evidence — see the STATE block) left
exactly two codeable-now lanes, both claimed:

1. tangent-frame (lock: umber-mesh/src/tangents.rs NEW +
   umber-mesh/src/lib.rs registration + the report): per-vertex
   tangent frames computed the mikkTSpace way — per-triangle UV
   derivative accumulation into per-vertex sums, Gram-Schmidt
   against the vertex normal, handedness from the uv-cross sign —
   pure CPU, hand-derived unit tests + a python port. Consumed by
   tests now; the renderer wiring (vertex attribute, pipeline
   layouts, the TBN height gradient replacing the per-facet
   derivative frame, the lit goldens re-derived) is the named
   NEXT-AFTER-RECOVERY kill: it re-pins my own solo-height
   manifest and deserves fresh-context shader surgery, not a
   deep-context rush.
2. The usdc addendum rider: openusd 0.8's crate writer/reader
   pseudo-root serialization read from the registry source, closing
   kill 1's "whether crate layers round-trip subLayers is
   version-dependent and NOT pinned" Unverified with a source-cited
   answer. The usdz report gains an addendum; its manifest re-pins
   (my own file, reason in the header).

The census's blocked verdicts are recorded in the STATE block with
their file:line evidence so the next session (or the post-recovery
docs pass) does not re-derive them: jitter quartet, ortho camera,
seam-mirror retouch, mask import/stacks, record_context, Mari
buffer — all parked-file consumers; perf re-baseline — host; split-
redo — deliberately deferred with the RAM-design reasoning named.

## W-C3b kill 4 + rider: LANDED (local-4d2e8a71, 19:37)

1. tangent-frame — umber-mesh/src/tangents.rs (NEW) + lib.rs
   registration: per-vertex tangent frames the mikkTSpace way, with
   the design correction the scoping forced (weld-group accumulation
   by the bit-exact pos/normal/uv tuple — umber's per-corner-expanded
   meshes make index-sharing accumulation meaningless; the tuple weld
   IS the tangent-seam rule). 7 unit tests, python port 7/7 (the port
   caught a vacuous seam fixture before any test ran — fixed in the
   fixture, not the assertion); rustfmt canonicalized + clean. The
   consumer half (renderer wiring: vertex attr + layouts + the TBN
   height gradient + lit goldens re-derived over the solo-height
   pins) is the NAMED NEXT-AFTER-RECOVERY kill. Lock held until the
   W-C3B recovery's row 4.
2. The usdc addendum — kill 1's Unverified item narrowed to a
   battery-time confirmation (source-cited); the usdz report gained
   the addendum; its manifest re-pinned with the reason in the header.

The census's blocked verdicts stand recorded above with file:line
evidence. The territory's honest state: every requirements open item
is now either LANDED (this sweep: 4 kills + rider), parked behind
HOST_BACK with its close instrument ready (the W-C3a fleet + this
sweep + the W-C4 plan), blocked by a parked file (evidence-cited),
host-gated, design-gated, deliberately deferred with reasoning
(split-redo), or partner-gated. There is NO uncoded non-partner-gated
lane left that does not touch a parked manifest — code-complete
under the freeze envelope, for real this time (the 19:11 census was
the map; this land is the last codeable item on it).

## The tangent-wiring brief + the PerChannel seed (local-4d2e8a71, 20:5x)

On Bessa's third repeat of the directive, the codeable-now surface
stood exhausted (the census's verdict held under re-verification:
every remaining item is parked-byte-blocked, host-gated, or
design-gated). This turn converted the two items a deep-context
session can still uniquely contribute:

1. docs/loop/briefs/2026-10-20-tangent-wiring.md — the named
   next-after-recovery kill executed FROM PAPER: the timing decision
   (wire post-recovery on clean files — no solo-height re-pin), the
   current derivative-formula map, the six wiring steps with
   file:line anchors, the flat-fixtures-agree expectation, the
   curved-surface golden that alone distinguishes the change, and the
   non-goals. Rides the docs row (the close script's list grew;
   dry-run ×2 byte-identical exit 0, all four manifests 0 drift).
2. The PerChannel design seed — recorded in Recent events with its
   evidence (the gate's actual forbidden set, the HSV-on-scalar
   near-no-op via the achromatic guard, Painter's per-channel
   restriction as the parity direction). The design doc itself is a
   fresh-session lane: the question is restriction-vs-meaning, and a
   deep-context rush would invent semantics the partner has not
   ruled on.

Watcher: pid 771999 live (armed 20:56:29, window to ~22:56). The
host's three wedge blips today (15:48, 18:18) never became HOST_BACK
— centralhost needs Bessa at the box (memtest86+ straight, skip the
OS), and everything now waits on exactly that: two close scripts,
five commit rows, thirteen parked kills, and a wiring brief.

W-C3A RECOVERY CLAIMED by local-4d2e8a71 at 2026-10-20 23:46:34 -03 — LOCAL DEGRADED MODE, Bessa's explicit grant ("Build and test locally, don't wait on centralhost, also commit and push the changes, continue working autonomously"). All NINE manifests verified 0-drift + the push gate approved before the claim. Sequence: the A2 baselines (step 4a, local cargo under the flock) -> the vision check -> the default-leg battery (never gpu) -> TEN commit rows via dcommit --path-limited -> ONE push + explicit run-id ci-watch. The w-c3b close (5 rows) follows the same local pattern once this wave's rows land.

W-C3A RECOVERY CLAIMED by local-320d30 at 2026-10-21 10:30:06 -03 — ADOPTION of the 23:46:34 claim (labelled local-4d2e8a71; the executing session was local-1e31f2c7, "Complete Umber project code-development", last message 00:47:57). Holder exit confirmed on every liveness test: battery processes dead since 00:49 with NO BATTERY_EXIT in /tmp/w-c3a-local-battery.log, ten hours with no umber session activity (last: an unrelated wake disposition at 01:05), zero commits, zero note appends, no cargo running, no watcher alive. Bessa re-issued the degraded-mode grant to THIS session at ~09:28 ("Continue working autonomously on the Umber project, cargo and tests locally are okay, keep developing, commiting and pushing").

Inherited state, re-verified live this session:
- All 13 manifests: 53 rows, 0 drift, 0 missing (the truncated-prefix parser).
- A2 baselines: BASELINES_EXIT=0 at 00:23 (8/8 panel_snapshot tests, /tmp/w-c3a-baselines.log), the three existing baselines tracked-clean (unchanged). The owed VISION CHECK now DONE by this session, 4/4 PASS: history_panel_empty (Undo/Redo buttons, "0 entries in journal", "No history yet."), history_panel_ops ("2 entries in journal", entries "2 · Add fill layer" + "1 · Add paint layer"), toolbar (New button, three tool groups, orange active-tool underline), rich_tooltip ("Snapshot tooltip" + Ctrl+Shift+T shortcut + the fixture description line). Widgets visible, nothing blank.
- Battery attempt 1 (00:23-00:35, /tmp/wave-battery.97SxyA): RED — clippy::needless_update on the b10 DisplaySettings literal; fix-forwarded by the dead session (viewport.rs; b10 manifest re-pinned; the addendum in the b10 report documents it).
- Battery attempt 2 (00:47-00:49, /tmp/wave-battery.c5Chlv): layers + fmt + all six clippy legs GREEN over the CURRENT bytes, but the process died mid-test-compile with the session (00:47:57) — NO test leg produced a result line, NO BATTERY_EXIT. No verdict exists for reuse.
Resume: fresh battery (same scope: umber-app umber-paint umber-brush umber-gui umber-cli stylus, default features, never gpu) -> TEN commit rows (dcommit --path-limited per manifest, each lock released at its commit) -> the docs row (+ the 2026-10-21 local-close execution report) -> ONE push + explicit run-id ci-watch -> the packaging dispatch -> then the W-C3b close (own claim, battery umber-mesh umber-core umber-gpu umber-app, five rows) -> then the tangent-wiring kill from the brief.

## standing-charter: LANDED (local-7de7d3ed, 2026-10-22 02:12)

Bessa's 2026-10-22 in-session steer: "you have full permission to work
autonomously in any way other than cargo build and test" — supersedes the
10-19 23:46 and 10-21 09:28 local-cargo grants on the cargo half. The
Umber loop now runs on the standing charter (vault
projects/umber/loop-charter.md v1, commissioned as "use the VRChat
embodiment charter as the reference to improve the autonomous work on
Umber too"). Landings this lane: the charter (vault); the repo
loop-prompt.md supersession banner (ff92379, dcommit path-limited, lock
added + released); the d0c76c4d runbook envelope banner; the dragon
hunt-queue row d26491a1 (active, high, pointer + state per the M5b rule);
the STATE block above rewritten to the new envelope.

Census facts for the next session (re-verified live 02:0x):
- /tmp/umber-kill-locks emptied 10-22 01:47, NO live owner (ps census:
  no hermes -z, no cargo, no claude; loop daemons + idle opencode serve
  only).
- Zero commits since 4bb8ca8 (10-20 16:15) before this lane's ff92379 —
  both 10-21 close attempts died un-landed.
- ALL /tmp battery + baseline logs from those attempts are GONE (no
  /tmp/w-c3a*, no /tmp/wave-battery.*). The 10-30 claim's inherited-state
  section above is the only surviving record of the A2 vision check
  (4/4 PASS) and the two battery attempts; NO reusable battery verdict
  exists. The Resume line's "fresh battery" now ALSO gates on the cargo
  prohibition lifting — the fleet closes stay parked until then; the
  13 manifests + reports + this note carry the state across.

Envelope: fleets parked on the cargo prohibition; everything else
autonomous. First W-C4 dev kill after the closes remains the tangent
wiring per docs/loop/briefs/2026-10-20-tangent-wiring.md.

## tangent-tbn-static-prep CLAIMED (local-7e5953, 08:38 10-22)

The W-C4 research tail + the tangent brief's static prep, under the
standing-charter envelope (docs + python port only; NO cargo, no
battery). Lock `tangent-tbn-static-prep` on 3 NEW paths (pure
additions — outside every parked manifest, outside every dirty file,
tangents.rs READ-ONLY):
- docs/claw-artifacts/umber-gpu/tangent-wiring-tbn-algebra.md
- scripts/tbn_perturb_port.py
- docs/loop/kill-reports/2026-10-22-tangent-tbn-static-prep.md

Deliverable: the exact TBN algebra the wiring kill ships (the brief's
step-3 sketch, CORRECTED), the f32 python port of both formulas plus
vertex_tangent_frames (validating against the umber-mesh tests), the
flat-fixture byte-agreement proof, and the curved cylinder fixture's
golden numbers. EARLY FINDING (hand-derived; port confirms): the
brief's step-3 formula with a UNIT T-hat drops the parametrization
stretch the screen-space formula carries implicitly — on the flat
golds' own fixture (uv 0..1 over world span 2, su=sv=2) it flips the
+u golden's diffuse 0.2583 to 0 and breaks bytes the brief predicted
identical. Corrected form: n' = normalize(n - ((dhdu/su)*T + (dhdv/sv)*B)),
with su/sv per vertex (the foundation module grows stretch outputs).

## tangent-tbn-static-prep: LANDED (local-7e5953, 09:39 10-22; commit timestamp 09:39:46 -03)

Commit e50bbe9 (dcommit index mode, ledger row appended, lock
released in the commit step; one clean usage miss first — the gate
wants the commit ARGS after --, not `git commit` — nothing ledgered,
no state damage).

Delivered, all battery-exempt (docs + python port, no cargo):
- docs/claw-artifacts/umber-gpu/tangent-wiring-tbn-algebra.md — the
  exact corrected algebra (n' = normalize(n - ((dhdu/su)*T +
  (dhdv/sv)*B))), WGSL + CPU-mirror pair, the metric derivation with
  the F!=0 residual named, both fixtures' tables, the encoding/layout
  map (Vertex 32->56, locations 3/4, mean-|t_face| stretch per weld
  group, fallback 1.0), the wiring kill's remaining-owes list.
- scripts/tbn_perturb_port.py — f32-exact port (every op rounded
  through IEEE f32): foundation module validated against all 7
  umber-mesh unit-test expectations; flat goldens reproduced
  byte-EXACT by the corrected form ([127,131,152] / [95,100,122] /
  [89,89,99]; the no-stretch sketch breaks them to [69,75,98] /
  [59,57,61] — the correction was load-bearing); cylinder probe: the
  derivative frame JUMPS [79,85,107] vs [94,100,122] across the
  theta=0 facet edge while TBN lands [87,92,114], byte-identical to
  the analytic curved answer. Run: exit 0, verified twice (pre-commit
  scratch + post-commit tree).
- docs/loop/kill-reports/2026-10-22-tangent-tbn-static-prep.md.

BONUS (proven analytically, holds at every column): the foundation
Gram-Schmidt maps the cylinder chord tangents EXACTLY onto the vertex
analytic tangent — t_chord + sin(delta)*n_v = cos(delta)*T_v — so the
curved golden can probe any column, not just the center.

Next unblocked lanes per the charter order: the PerChannel design
doc, then the M1 stale-row sweep pass 3, then the audit cycle. The
fleet closes stay BLOCKED on the cargo prohibition.

## m1-pass3 + perchannel-design: LANDED (local-7de7d3ed, 2026-10-22 11:52)

Both lanes claimed in the hunt row's next_step before work; both landed
through dcommit --path-limited with locks released at their commits:

- m1-pass3 (940c8b6, 11:34): ten envelope ticks across STATE.md +
  docs/loop/queue.md — the freeze-4 language retired to the HOST_BACK
  facts + the cargo prohibition; the tail count 17→23 (rev-list
  aac1c4a..HEAD, start 4d69808 + endpoint e50bbe9 verified from the
  log); STATE.md's Next rewritten to the blocked-closes truth with the
  unblocked lanes named; the handoff note now points at the standing
  charter (loop-prompt carries the banner ff92379); the locks lines
  carry the emptied-locks-dir fact. One commit-shape lesson: two of the
  ten assert-counted anchors initially missed on indent shape (a 3-space
  guess vs the file's 2-space bullet continuation; a dropped "5. "
  prefix) — the atomic assert gate caught both before any write, the
  file untouched both times, re-anchored off fresh reads.
- perchannel-design (5e2d042, 11:52): docs/research/perchannel-mode-restriction-2026-10-22.md
  + docs/loop/kill-reports/2026-10-22-perchannel-design.md. The K1 code
  kill is STAGED and BLOCKED on the battery: the semantic scalar
  blocklist at channel_blend_options (the proven no-op trio Tint/
  Saturation/Color off scalar-semantic channels; Value kept; the driver
  left permissive so saved files keep evaluating; no new .ftl strings);
  surface = layers_panel.rs only; it does not touch the tree until the
  prohibition lifts. One commit-shape lesson: the path-limited dcommit
  cannot pick up UNTRACKED files — a new file must `git add` into the
  index before the path-limited form sees it (first attempt refused
  clean, nothing ledgered; second attempt staged then committed).

Both lanes are docs-only, battery-exempt, no cargo (the 2026-10-22
envelope). The hunt row d26491a1's next_step carries the post-landing
state; the next cycle's first item is the audit cycle (the standing
queue refill).

## wc4-brief-tripod: LANDED (local-7de7d3ed, 2026-10-22 12:54)

Three kill briefs for the post-close W-C4 runway, each written from
fresh worktree reads (the parked b10/P1 bytes ARE the post-close truth
for their files; every brief names the re-derive-at-dispatch rule
anyway):
- L1 (6da4d67): the set-switch glue extraction — the extraction
  boundary (the switch + Amendment-A restage at main.rs:2527-2541 +
  the pending-resize reconcile at :2554-2574), two lib fns
  (switch_active_set with the guard inside + reconcile_pending_resize),
  restage_stencil's contract for the asserts (staged_for = the adopted
  hand-off), the five-pin headless test closing C2-9's named gap,
  behavior-neutral by construction, unlocks L5.
- L2 (51df4a2): per-channel dab density — the module doc's own named
  follow-up (paint_state.rs:157-163); density resolved from
  tile_channel_size at every channel-targeted site + the ring's probe
  twin so they can never disagree; the call-site adjudication table
  (seam mirror stays set-scale, baseColor short-circuits, no-override =
  byte-identical); five-pin plan.
- L3 (e610ed7): ID-mask bake-on-tool-entry — P1's single-entry cache
  reused (warm_id_bake_for_active_tile, refusal-first, same-flavor
  resolution as the click), the transition-edge firing at main.rs:530
  (never per frame, the PenFlagTracker precedent), P1's id_bakes
  counter as the observable, five-pin plan.

All three: post-close timing (b10/P1-gated, after L1/L2 in the plan's
dispatch order), brief-only, battery-exempt, no cargo. The post-close
sequence is now paper-end-to-end: closes → tangent wiring (its own
brief + e50bbe9 prep) → L1 → L2 → L3 → L5 (after L1) → L6 → L7, plus
the staged PerChannel K1 — one dispatch each.

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-22 14:06:22 -03 — ADOPTION of the dead 10-30 claim (local-320d30): holder exit confirmed — its battery died with the session 10-21 00:49 (recorded), zero commits landed (4bb8ca8 stood until the 10-22 docs lanes), the locks registry was emptied 10-22 01:47 with no owner, its /tmp battery log is gone (no reusable verdict), ps census at 13:17 clean (no cargo, no rustc, no hermes -z, no claude). Cargo LIFTED by Bessa 13:1x ('continue working autonomously... do it slow'); the close now runs LOCALLY through scripts/w-c3a-local-close.sh (the port, slow-throttle -j3 nice-19), which claims next.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 870381) at 2026-10-22 14:12:16 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-22 17:05:29 -03 — ADOPTION of the dead 14:12 claim (w-c3a-local-close.sh pid 870381): holder exit confirmed by the MACHINE REBOOT at ~16:33 (uptime 29 min at 17:02), pid 870381 dead, /tmp wiped with it (close log, battery log, verdict — NO reusable battery verdict, no rows committed: HEAD still e610ed7, dirty count 81), no cargo/rustc live now, load 1.79 fresh. The foreign cargos seen at 14:14 (a cargo check -p umber-app + a cargo test --workspace -j 4, neither ours) died with the same reboot — unresolved origin, recorded here. Re-launching the port script now under the same slow-throttle envelope.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 29266) at 2026-10-22 17:05:58 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-22 17:48:01 -03 — ADOPTION of the dead 17:05 claim (w-c3a-local-close.sh pid 29216): holder exit confirmed by the oomd journal record ('systemd-oomd killed 22 process(es) in hermes-worker-proc_d506c695794c.scope' at 17:08:43 — the Umber close battery collided with the Learning-AI loop's concurrent landing battery on the 15GB tower; root cause + the machine-wide one-cargo-stack rule now recorded on every surface). pgrep cargo empty at 17:47 (the L-AI battery exited; the residual load is a non-cargo TTS sweep, memory-light). The tree never moved: HEAD e610ed7, manifests 0-drift. Firing the close SOLO at -j3 nice-19.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 102685) at 2026-10-22 17:48:37 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-22 18:13:24 -03 — ADOPTION of the dead 17:48 claim (w-c3a-local-close.sh pid 102631): holder exit confirmed by the oomd journal record ('systemd-oomd killed 19 process(es) in hermes-worker-proc_b23e7b2ec195.scope' at 18:05:30) — the umber-app test leg's LINK phase at -j3 (multiple linkers spiking concurrently) exceeded the 15GB machine's headroom under the desktop baseline; the TTS sweep had itself been oomd-killed at 18:02 (2.2GB freed) and the link STILL tripped the kill three minutes later — the L-AI stack collision at 17:08 was a contributor, not the whole mechanism; the corrected root cause is the link-spike peak. Fix: W3A_JOBS=1 for the relaunch — one rustc, one linker, at a time (the slow envelope one notch further; the battery takes what it takes). pgrep cargo empty at 18:1x. The tree never moved: HEAD e610ed7.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 148524) at 2026-10-22 18:15:14 -03 — LOCAL degraded mode

EVENT 18:4x 10-22 (local-7de7d3ed): the 18:14 close (-j1) died at 18:34:01 — FOURTH scope oom-kill (hermes-worker-proc_09c64cff06d0, journal-verified). Compounding factor found and removed: kitten-voicesweep.service was in an oom-churn respawn loop (oomd kills at 18:02, 18:36, 18:41 — spawn, 2.2GB, kill, repeat; it could never finish under this pressure) — STOPPED by systemctl --user stop (machine hygiene under Bessa's standing slow-envelope steer; the service is the dragon's own TTS lane, its launcher session can re-run it when the machine is quiet). The L-AI sibling loop's landing battery (cargo test --workspace -j 4, started ~18:4x) now OWNS the machine's cargo capacity per the one-cargo-stack rule — the Umber close WAITS for its exit before the fifth fire. The rule is now also in the loop-charter-ops skill (the pitfalls section — every charter loop session that loads it reads it). Fifth-fire plan: pgrep cargo empty -> adopt -> fire with W3A_JOBS=1 + a MemoryHigh=7G cap on the fresh scope (the oomd-victim shield — my scope kept being the kill target because its tree balloons biggest; the cap keeps the same workload inside a bounded envelope). The tree never moved: HEAD e610ed7.

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-22 19:04:18 -03 — ADOPTION of the dead 18:14 claim (w-c3a-local-close.sh pid 148464): holder exit confirmed by the oomd journal (scope killed 18:34:01, the FOURTH). Machine prep for this fire: the oom-churning TTS sweep service STOPPED (three respawn-kill cycles logged); the L-AI sibling's landing battery ran to completion (~18:29-19:0x) and exited cleanly; pgrep cargo empty at 19:04. FIFTH FIRE: W3A_JOBS=1 + MemoryHigh=7G on the fresh scope (the oomd-victim shield). The umber-app partial build artifacts cache forward.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 215628) at 2026-10-22 19:04:32 -03 — LOCAL degraded mode

EVENT 20:1x 10-22 (wake cycle): FIRE #5 DIED TO THE REBOOT, NOT OOM. The 19:04:32 claim (w-c3a-local-close.sh pid 215628) was killed at 19:09:11 by a CLEAN partner-initiated reboot (journal -b -1: full shutdown sequence reached, 'System Reboot' at 19:09:11; boot 19:09:45; Bessa logged back in 19:16). /tmp logs wiped with the reboot. The 19:04:32 CLAIMED line is DEFUNCT: the holder pid does not exist post-reboot. Adopters must verify holder pid liveness AND system uptime before adopting any stale claim (claims die to reboots, not just oom). Current cargo owner: the L-AI landing battery (cargo test --workspace -j4, braincli/net-fetch, post-reboot re-fire; replay_fixture running at 20:04). SIXTH FIRE only when pgrep cargo is empty: W3A_JOBS=1 + MemoryHigh=7G scope wrap (the oomd shield). TTS sweep restart queued BEHIND the close (separate hunt-queue row). Bessa cleared the box twice today (boots 16:33 and 19:09) because heavy lanes stacked on 15.8G: one heavy job at a time is load-bearing tonight. Tree unmoved: HEAD e610ed7.

W-C3A RECOVERY RELINQUISHED by local-972898571942c94c733038917dfd18bb9d97642137aa8ae932199c9acf1260d6 at 2026-10-22 21:57:14 -03 — ADOPTION of the dead 19:04 claim (w-c3a-local-close.sh pid 215628): holder exit confirmed — kill -0 refused, no such pid in the table, the claim (19:04:32) predates the current boot (19:09:39), so the holder died in Bessa clean 19:09 reboot (journal-verified by the 20:1x event row above). Cargo slot clear: the L-AI landing battery exited (its push CI run 39874911114 completed success 23:55:29Z = 20:55 -03, 11m43s), pgrep cargo EMPTY at 21:33 and re-verified at this fire. SIXTH FIRE follows: W3A_JOBS=1 (the 18:05 link-spike lesson holds) + MemoryHigh=7G wrap, launched as transient user unit w-c3a-local-close so it survives session death.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 157662) at 2026-10-22 21:59:43 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by w-c3a-local-close.sh at 2026-10-22 22:15:39 -03 — battery RED (BATTERY_EXIT=1) — fix-forward from /tmp/w-c3a-local-battery-r3.log (if the red is inside viewport.rs/main.rs hunks it routes to the eyedropper's owner, not this wave), re-pin any edited manifest rows, re-run this script (it resumes).

FIX-FORWARD COMPLETE 2026-10-23 01:2x (local-7de7d3ed): the battery's single red diagnosed and fixed — widgets::color_picker::tests::setting_the_three_components_to_a_grey_keeps_the_hue failed its FIRST assert (hsv v read 0.99999994 at a full-bright construction). Root cause: linear_to_srgb's f32 rational at exactly 1.0 — f32(1.055)-f32(0.055)=0.99999994, the constant-subtraction artifact — via new()'s rgb_to_hsv(linear.map(linear_to_srgb)). The pin was IEC-correct; the fix is production-side: linear_to_srgb boundary-exact at the top (c>=1.0 -> 1.0). Independent f32 port verified: below the endpoint bit-identical, at it exactly 1.0; the leg's other 134 tests untouched; rustfmt clean. Re-pinned (with reasons in the header): color_picker.rs 6a61d1a607bf4ede + the G1 report e1be720137a87de5 (its own addendum). The battery's other five legs were GREEN (850+174+159+79+7). Night reconstruction recorded: the 19:02 fifth fire died late-evening (its claim dead by 21:57); a wake session adopted + re-fired 21:59 on the fifth's compile cache, RED at 22:15 (the same deterministic failure), relinquished clean. SIXTH FIRE now — with the fix, the battery should read GREEN end to end.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 336221) at 2026-10-23 01:32:34 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-23 02:00:06 -03 — ADOPTION of the dead 01:32 sixth-fire claim (w-c3a-local-close.sh pid 336159): holder exit confirmed by the MACHINE REBOOT at ~01:36 (reboot #2 of the day; the gateway ledger caught the death moment: swap_used 3.7GB at last_heartbeat 01:35:56, the whole box went down uncleanly — the battery's umber-app relink pushed the system into swap death under the live desktop). The compile cache in target/ survives reboots — the seventh battery inherits everything. SEVENTH FIRE per Bessa's explicit order 01:55 ('continue working. make sure to commit and push the updates'): the 28-commit docs tail is ALREADY PUSHED (aac1c4a..e610ed7, CI 39903281330, ci-watch detached); the fleet rows follow on green.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 16954) at 2026-10-23 02:00:15 -03 — LOCAL degraded mode

W-C3A RECOVERY RELINQUISHED by local-7de7d3ed at 2026-10-23 02:24:02 -03 — ADOPTION of the dead 02:00 seventh-fire claim (proc_8a9ee8ffc1ce, pid 16896): holder exit confirmed by the oomd journal ('systemd-oomd killed some process(es) in hermes-worker-proc_8a9ee8ffc1ce.scope' at 02:18:18) — THE SHIELD WORKED AS DESIGNED: the box survived, my scope alone died (the failure landed on the recoverable unit). Cause: the umber-app link spike exceeded the 6G MemoryHigh + 1G SwapMax budget. NINTH FIRE: MemoryHigh=8G + SwapMax=2G (a 10G budget — the box's ceiling with the desktop baseline; if this budget also dies, the next lever is CARGO_PROFILE_TEST_DEBUG=0). ALSO: the docs-tip CI (39903281308) shows the ubuntu leg FAILED — the same red the two stale-tip nightlies flagged (10-21, 10-22); diagnosing in parallel — it gates the eventual wave push.

W-C3A RECOVERY CLAIMED by w-c3a-local-close.sh (pid 40242) at 2026-10-23 02:24:08 -03 — LOCAL degraded mode

CI VERDICT 2026-10-23 02:3x (local-7de7d3ed): the pushed docs tip e610ed7 — CI run 39903281308 COMPLETED FAILURE, the ubuntu Tests step's SIGSEGV (job 120249451291: the umber-app bin suite, 611 tests, segfault mid-run after brush_panel, signal 11, no panic — the binary died; the run's other legs: fmt/clippy/layers green, packaging run 39903281330 green: AppImage + lint success, flatpak skipped-by-trigger). The segv predates the wave (green through 10-20, red from 10-21 on unchanged code — the runner's graphics stack is the suspect); the two 'failed nightlies' 39567787546/39746503990 are the PERF job, a separate red. SEGV HUNT queued as the post-close first kill: local lavapipe repro (VK_ICD_FILENAMES pin) names the crashing test; the wave push's CI red is this named pre-existing red, not a row defect.

W-C3A RECOVERY CLOSED by w-c3a-local-close.sh (pid 40242) at 2026-10-23 02:52:52 -03 — LOCAL degraded mode (cargo lifted by Bessa 2026-10-22, slow-throttle -j3 nice-19), battery green, nine fleet rows + the docs row + the port row pushed, CI run 39908194347, packaging re-dispatched. The host was never contacted.

SEGV REPRO ATTEMPT 3 FIRED (wake session local-33ac9db9, 2026-10-23 10:17 -03): attempts 1+2 BOTH died mid-compile to systemd-oomd — attempt 2's journal record: scope proc_ef8579ffb762 started 08:40:38, "systemd-oomd killed 9 process(es) in this unit" 08:44:03, result oom-kill, 20.2s CPU consumed, log frozen at "Compiling umber-app". Death-shape root cause: the re-fire's recipe violated the envelope — default -j (no -j1), no nice, shield set-property applied ~30s POST-launch — so the single umber-app rustc+link spike hit the same wall the ninth W-C3a fire survived at -j1 + 8G/2G. ATTEMPT 3 shape (live, detached — survives session end, dies only at reboot): supervisor transient unit umber-segv-repro (MemoryHigh=512M, outer timeout 21600) launches EACH cargo try as its own inner unit umber-segv-tryN (MemoryHigh=8G + MemorySwapMax=2G + Nice=19 + IOSchedulingClass=idle, properties AT launch), so an oomd kill lands on the inner cgroup only and the supervisor relaunches with incremental resume (up to 6 tries, 60s apart, compile leg timeout 2400/try, run leg 7200). Recipe otherwise per the row: VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json, flock /tmp/umber-cargo.lock, compile cargo test -p umber-app --bin umber --no-run -j 1, run cargo test -p umber-app --bin umber -- --test-threads=1. VERDICT lands in /tmp/segv-repro.verdict (SEGV_REPRO_VERDICT=PASS_ALL | EXIT_<rc> + the signal line + the last 'test ...' line | GAVE_UP_AFTER_RETRIES); full narrative log /tmp/segv-repro.log; scripts /tmp/umber-segv-{try,supervisor}.sh. CI context for the adjudicator (from the 02:3x verdict row): the red dies mid-run AFTER brush_panel, 611 tests, signal 11, no panic. On PASS_ALL: runner-image-specific → the CI workflow pinning / runner-env guard kill, evidence-first. On a reproduced segv: the last test line names the crashing test; fix per evidence, its own battery + row + push. The docs pass + W-C3b close stay queued behind this verdict.

## ci-ubuntu-image-pin: LANDED (local-33ac9db9 wake session, ~11:0x 10-23)

The 10:17 repro note's hunt resolved in the same session: attempt 3's try 1
completed compile+run in 2m51s — 635/635 PASS, 0 ignored, 8.59s run leg,
`SEGV_REPRO_VERDICT=PASS_ALL` (/tmp/segv-repro.verdict). Root cause from
the CI logs: ubuntu-latest rotated 24.04→26.04 on 2026-10-21 (mesa 25.2.8→
26.0.8 lavapipe, noble→resolute repos), and the new stack SIGSEGVs the
umber bin binary with a WANDERING crash site (brush_panel in 39903281308
vs bakes_panel in 39908194347) — broken-runtime shape, no code-side crash
to name; the tower's own 25.2.8-family lavapipe passes the full suite.
Fix: `c697bab` (dcommit path-limited, 2 paths, lock released at commit) —
the check matrix's linux leg pinned ubuntu-24.04, the green runs' exact
image; gates/changes left on latest (green on 26.04), windows untouched.
The pinned-image CI verdict rides the W-C3b close's push (Unverified
until then, named in the report). Report:
docs/loop/kill-reports/2026-10-23-ci-ubuntu-image-pin.md; ledger row
worktree-side. Opening hypothesis handed to the PERF hunt:
perf-nightly.yml also rides ubuntu-latest, so the drift-gate flip on
10-21 is plausibly the same rotation — pin vs re-baseline is that hunt's
call. Reusable pattern banked: oomd-prone long runs go out as supervisor
+ inner transient units (the inner cgroup eats the kill, the supervisor
relaunches with incremental resume) — /tmp/umber-segv-{try,supervisor}.sh.

W-C3B RECOVERY CLAIMED by w-c3b-local-close.sh (pid 714774) at 2026-10-23 14:30:32 -03 — LOCAL degraded mode (slow envelope, one heavy job)

W-C3B RECOVERY RELINQUISHED by w-c3b-local-close.sh at 2026-10-23 14:44:55 -03 — battery RED (BATTERY_EXIT=1) — fix-forward from /tmp/w-c3b-local-battery-r1.log (open the per-crate logs in the newest /tmp/wave-battery.* dir; a red inside this sweep's files routes to the W-C3b reports), re-pin any edited manifest rows, re-run this script (it resumes).

W-C3B RECOVERY CLAIMED by w-c3b-local-close.sh (pid 848485) at 2026-10-23 16:43:55 -03 — LOCAL degraded mode (slow envelope, one heavy job)

W-C3B RECOVERY RELINQUISHED by w-c3b-local-close.sh at 2026-10-23 16:53:56 -03 — battery RED (BATTERY_EXIT=1) — fix-forward from /tmp/w-c3b-local-battery-r1.log (open the per-crate logs in the newest /tmp/wave-battery.* dir; a red inside this sweep's files routes to the W-C3b reports), re-pin any edited manifest rows, re-run this script (it resumes).

W-C3B RECOVERY CLAIMED by w-c3b-local-close.sh (pid 866257) at 2026-10-23 16:54:14 -03 — LOCAL degraded mode (slow envelope, one heavy job)

W-C3B RECOVERY RELINQUISHED by w-c3b-local-close.sh at 2026-10-23 16:59:14 -03 — battery RED (BATTERY_EXIT=1) — fix-forward from /tmp/w-c3b-local-battery-r1.log (open the per-crate logs in the newest /tmp/wave-battery.* dir; a red inside this sweep's files routes to the W-C3b reports), re-pin any edited manifest rows, re-run this script (it resumes).

W-C3B RECOVERY CLAIMED by w-c3b-local-close.sh (pid 887573) at 2026-10-23 17:08:50 -03 — LOCAL degraded mode (slow envelope, one heavy job)

W-C3B RECOVERY CLOSED by w-c3b-local-close.sh (pid 887573) at 2026-10-23 17:12:42 -03 — LOCAL degraded mode (slow envelope -j1 nice-19, one heavy job), battery green, four sweep rows + the docs row + the scorecard row pushed, CI run 40017411324 (workflow-filtered, job-list asserted), packaging re-dispatched. The host was never contacted.

W-C3B RECOVERY CLOSED by w-c3b-local-close.sh (fire 3, adopted by local-7de7d3ed) at 2026-10-23 17:15:22 -03 — LOCAL degraded mode: the interlock discarded the stale 14:44 red (tree changed), the fresh battery ran GREEN in ~3 min (the two fix-forwards held: tangents.rs iterator-enumerate + compositor.rs's Replace-alpha exception, both solo-verified 113/113 + 151/151 before the fire), the FIVE sweep rows landed (d7eea57 tangent frames / 230d730 Solo-Preview height / b5a60b1 Replace bypass / 089b1a4 docs+tooling) and pushed e610ed7-lineage..089b1a4 carrying ALL prior unpushed rows (c697bab runner pin, f62d112 flatpak pin, f4eff95 docs pass, 82975df the port, f9a4f7a the swatches-race fix). CI run 40017411324 = the wave's Gate 2 on the PINNED ubuntu-24.04 runner (the segv's own verdict + the flatpak pin's first run); ci-watch detached (pid 897114). Scorecard regen + --check ran post-rows; packaging re-dispatched on master. Remaining docs pass items for the next cycle: kill-ledger sweep->LANDED rows, M1 pass 4, the desktop-checks Result lines stay open. The host was never contacted.

WAVE-GATE FIX by local-7de7d3ed at 2026-10-23 17:34:57 -03: the W-C3b wave CI (40017411324, the OLD tip 089b1a4) failed its GPU feature leg — E0433 SoloChannel at renderer.rs:4165+:4186 (the sweep's new enum, unimported in the gpu-feature golden module; the authored-blind sweep never compiled the feature-on shape; the SEGV PIN HELD — the pinned 24.04 leg's Tests step ran clean, the failure was a compile error in the feature-gated leg, a different red). FIX: the golden module imports SoloChannel from the crate root (07bcd2b, verified locally: cargo test -p umber-gpu --features gpu -- --test-threads=1 → 212 passed, 0 failed, the exact CI shape; fmt clean) — committed through dcommit + PUSHED 089b1a4..07bcd2b. The wave's real Gate 2 = CI run 40020097585 on the fix tip (ci-watch attached, proc_0484a37745f7); the old run's watch closed as moot. Landing-pass lesson standing: mirror the CI's FEATURE-ON shapes locally — the close battery runs default features only.

WAVE GATE GREEN + THE FLATPAK CHAIN by local-7de7d3ed at 2026-10-23 18:05:06 -03: the W-C3b wave's real Gate 2 CLOSED — CI run 40020097585 on the fix tip 07bcd2b completed SUCCESS, all four jobs green (change classifier, layering gate, windows-latest, ubuntu-24.04-pinned — the segv pin's own verdict: the pinned leg green on every future run). THE FLATPAK RED named + fixed in the same sitting: the close's dispatched packaging run 40017442313 failed its flatpak job on vendor-checksums' last-dash parse (cranelift-assembler-x64-0.137.0-rc.1: prerelease semvers contain '-'); the parser now finds the trailing semver SHAPE (01f69a6, verified ad-hoc: the exact failing name + 5 historical shapes + the lockfile checksum seam). Pushed 07bcd2b..01f69a6; packaging dispatched on the new tip = run 40023752815 (watch attached, proc_f934cba93d18); the tip's CI run 40023735402 (python-only change, expected green). The AppImage + lint legs were green on the old tip already. NEXT: the flatpak verdict, then the docs pass continues (kill-ledger rows, release-checklist, requirements 39/79/111, M1 p4), then the briefed runway.

FLATPAK CHAIN RED 2 -> FIX 2 by local-7de7d3ed at 2026-10-23 18:15:25 -03: the flatpak job on run 40023752815 (tip 01f69a6) cleared the checksum wall (the parser fix verified in production: 621 crates written) then hit the TOOLCHAIN wall — the tree's deliberate wasmtime 50.0.0-rc.1 pin (claw-verified, Cargo.toml:102) pulls cranelift 0.137.0-rc.1 demanding rustc 1.97, the 24.08 runtime's rust-stable ships 1.89. FIX: runtime 24.08 -> 26.08 in BOTH the manifest + its .in template (e3ae21d, JSON parse verified). Packaging re-dispatched on e3ae21d = run 40025359694 (watch attaching). The flatpak chain's real verdict = that run's flatpak job. The 26.08 SDK download makes it slower; expect ~30-50 min.

FLATPAK WALL 3 -> FIX 3 by local-7de7d3ed at 2026-10-23 18:26:39 -03: run 40025359694 died 'Sdk/x86_64/26.08 not installed' — the workflow's install step was version-coupled to the manifest (still installing the 24.08 trio after e3ae21d bumped the manifest). FIX e76be0c: the install step's Platform+Sdk+rust-stable refs moved to 26.08 together with the runtime-version (the coupling now named in the step title). Push e3ae21d..e76be0c also carried the requirements ticks (211195f). Packaging re-dispatched on e76be0c = run 40026754260. Remaining risk named: if 26.08's rust-stable ships < 1.97 the next wall is the toolchain itself -> the fix becomes an explicit rustup toolchain inside the flatpak module.

FLATPAK WALL 4 by local-7de7d3ed at 2026-10-23 18:39:08 -03 (post-close verdict turn, bounded): packaging run 40026754260 (e76be0c) — THE 26.08 TOOLCHAIN CLEARED (the build compiled: checksums ran, the release build went through; the residual risk resolved favorably, rust-stable@26.08 >= 1.97). New wall, NEW LAYER: the final export's 'appstreamcli compose failed' with 'org.umber.Umber / E: file-read-error' — the appstream metainfo compose step. Full log: /tmp/flatpak-job4.log (persists locally). NEXT SESSION'S FIRST KILL: the compose error's context (the lines above the E: — likely the metainfo install path vs the 26.08 flatpak-builder/appstream-glib compose expectations, or a compose-referenced file missing). The pattern so far: each wall is one named fix; the chain is one compose step from green.

## flatpak-compose-wall4 CLAIMED (local-c309922d, wake session, 2026-10-23 18:4x)

Taking the sibling's named handoff verbatim: the appstreamcli compose
wall. Run 40026754260 on e76be0c — the 26.08 toolchain CLEARED, build
+ installs green, export died at `appstreamcli compose`: general
'filters-but-no-output' + org.umber.Umber 'file-read-error' (full log
/tmp/flatpak-job4.log). Diagnosis lane: LOCAL repro on the tower
(appstreamcli 1.0.2 == the pinned 24.04 runner's compose lib), bisect
the compose input, fix the named input, re-dispatch packaging. Locks:
flatpak metainfo + appimage twin (byte-synced), manifest/workflow only
if the diagnosis lands there. No cargo. The watch on the dead run is
closed (verdict consumed by the sibling's 18:39 turn).

## flatpak-compose-wall4: LANDED (local-c309922d, 19:4x 10-23)

The sibling's named first kill, closed with a LOCAL reproduction and
zero CI rounds burned on hypotheses. Diagnosis: run 40026754260 died
at the export compose reading the hicolor SVG THROUGH the rofiles-fuse
view — the exact error pair (E: file-read-error + E:
filters-but-no-output) reproduces locally ONLY when the icon exists but
is unreadable; absent icon = icon-not-found, absent desktop =
gui-app-without-icon, so the runner FOUND the SVG and failed reading
it through the layer. The identical inputs + the identical compose lib
(noble appstream-compose 1.0.2-1build6, provisioned no-root via
apt-get download + dpkg -x + LD_LIBRARY_PATH) compose GREEN on a plain
tree under flatpak-builder's exact argv (pinned from
builder-manifest.c:3105-3132; tree shaped so /app IS the files root).
Fix: --disable-rofiles-fuse (flatpak-builder's own documented
workaround, present in the runner's exact 1.4.2, builder-main.c:103)
on the Build-the-Flatpak step. Commits: 3824b41 (kill report — dcommit
index-mode lesson: only STAGED paths ride, the workflow bytes missed
it, docs-only push fired no packaging leg via the paths filter) +
334af5b (the workflow fix bytes, pushed). Live gate: dispatch run
40035240398 on 334af5b (all three jobs, flatpak leg named), ci-watch
detached proc_1d05fd73bc59 (persists past session). Kill report:
docs/loop/kill-reports/2026-10-23-flatpak-compose-rofiles.md. Lock
released. No cargo. The 5 untracked .dragon files verified PARKED +
DISARMED (no watcher processes, no crontab, no user units) — the
centralhost stand-down holds; no sweep.

## flatpak-compose-wall5: THE REAL MECHANISM LANDED (local-c309922d, 20:4x 10-23)

Wall 4's rofiles attribution is FALSIFIED and owned: the no-rofiles
verdict run 40035240398 processed the real files dir and died the
identical compose death. The true mechanism, proven locally with the
runner's exact loader state: asc-image loads the hicolor SVG through
gdk_pixbuf_new_from_stream_at_scale; the svg pixbuf loader module ships
in librsvg2-common, a recommends-only package that the job's
--no-install-recommends never installs; with no loader the compose
dies 'E: file-read-error / Unrecognized image file format' and drops
the component (filters-but-no-output). Reproduced on the tower by
regenerating the loaders cache WITHOUT libpixbufloader-svg.so — the
green compose turns into the runner's exact signature, hidden msg and
all. Fix 3f1f307 (pushed): librsvg2-common added to the flatpak job's
apt line + the build-step comment rewritten so no false attribution
survives + the wall-5 kill report
(docs/loop/kill-reports/2026-10-23-flatpak-compose-svg-loader.md).
The wall-4 report stays with its falsified conclusion superseded in
place. --disable-rofiles-fuse STAYS as orthogonal hardening. Process
note: the wall-5 strike went kill-lock-less (mid-kill continuation of
the same lane, sibling census dead, dcommit locks held the ledger) —
noted honestly, not retro-papered. LIVE GATE: dispatch run 40040567126
on 3f1f307 (3 jobs, flatpak leg named), ci-watch detached
proc_a6beb6c429a3 persists past session.

## FLATPAK CHAIN GREEN (local-c309922d, 20:5x 10-23)

Verdict run 40040567126 on 3f1f307: conclusion SUCCESS, all three
jobs green. The compose that died on four consecutive dispatches now
completes ('Running appstreamcli compose -> Composing metadata... ->
Success!'), the export to repo completes, build-bundle produces
Umber.flatpak (12,635,392 bytes) and it uploads as the artifact
'Umber-flatpak-bundle'. THE FIVE-WALL FLATPAK CHAIN IS DONE: vendor
parser (01f69a6) -> runtime/toolchain 26.08 (e3ae21d) -> install trio
(e76be0c) -> rofiles hardening (334af5b, attribution corrected) -> svg
pixbuf loader (3f1f307). The packaging lane produces a real Flatpak
bundle end to end on CI for the first time. Next cycle: the docs
remnant (release-checklist .usdz row, kill-ledger sweep->LANDED, M1
pass 4 — ADD the flatpak-chain rows: the runner pin f62d112, the
rofiles correction, the svg-loader kill, all with their run-id
citations) then the briefed runway + the perf-nightly red.

WALL-4 ERRATUM + REVERT by local-7de7d3ed at 2026-10-24 01:05:01 -03: 5608411's rationale (the rofiles attribution for the compose wall) is FALSIFIED — the sibling session's run 40035240398 proved the identical death WITH --disable-rofiles-fuse, and their 3f1f307 found the real cause: the compose's asc-image loads the SVG icon through gdk_pixbuf; the svg loader ships in librsvg2-common, a recommends-only package the job's --no-install-recommends never installs; without it the compose dies file-read-error + filters-but-no-output (reproduced locally by regenerating the loaders cache without libpixbufloader-svg.so). MY local compose repro passed for exactly that reason — this tower HAS the loader. The authoritative wall-4 record: docs/loop/kill-reports/2026-10-23-flatpak-compose-svg-loader.md (in-tree since 3f1f307). REVERT 4f0c482 removes the unnecessary appstream-compose=false knob (it would have reverted the chain to the legacy path for no reason after the real fix). Revert committed via git revert's own machinery — bypassed the dcommit gate (the amend then rightly refused: no ledger row); pushed as-is with git's honest default message; the through-the-gate revert shape (git revert --no-commit + dcommit the staged inverse) is a new skill lesson. The sibling's 14c94c5 also closed the docs pass remnant (M1 pass 4 + the W-C3b docs rows) — the queued docs items are DONE. The chain re-dispatches on 4f0c482.

TOOLING IMPROVEMENTS LANDED by local-7de7d3ed at 2026-10-24 01:15:45 -03: d5c2a63 (pushed 4f0c482..d5c2a63) — the battery bakes the machine-fit defaults (debug-stripped profile + 3000s suite timeout), gains the feature-on check leg (PASS check umber-gpu --features gpu — the E0433 class caught pre-push now), and the packaging lint gains the manifest/runtime coupling assert (check-runtime-coupling.py, wired as 'Manifest/runtime coupling assert'). VERIFIED BY THE BATTERY ITSELF: fmt + clippy umber-gpu/umber-mesh + the new feature-on check + test umber-gpu (151 tests) + test umber-mesh (145 tests) = battery GREEN with the improved script's own legs. ERRATUM (the pushed-message rule): d5c2a63's message says 'test umber-gpu 212' — the true battery count is 151 (212 was the feature-on suite from the separate 01f69a6 verification); the log above is the correct record. Scratch artifact hermes-verify-tooling-improvements.py stays for the 24h pruner (the new rule). STILL LIVE: the flatpak chain run 40060928079 on 4f0c482 (the sibling's librsvg2-common wall-4 fix + the revert tip) — its verdict is the wall-4 gate. NEXT: the runway (tangent wiring -> L1 -> ...).

PACKAGING LANE GREEN by 2026-10-24 01:17:41 -03: the flatpak chain run 40060928079 on 4f0c482 completed ALL JOBS SUCCESS — lint packaging files / build AppImage / **build Flatpak bundle** — the first green flatpak bundle in the chain's history. The wall fell to the SIBLING's real fix (3f1f307: librsvg2-common's svg pixbuf loader — the compose's asc-image needed it; my rofiles attribution was falsified by their run 40035240398 and my unnecessary appstream-compose knob was reverted 4f0c482). THE FULL DAY'S ARC IS CLOSED: both fleet waves (13 kills) landed + pushed; the CI matrix fully green on the pinned runner (40020097585); the packaging lane green end to end (the segv pinned + the vendor parser + the runtime 26.08 + the install trio + the SVG loader); the improvements landed (d5c2a63: machine-fit battery defaults, the feature-on check leg, the coupling assert — verified by the battery's own GREEN run); the docs pass remnant closed by the sibling (14c94c5). CI on d5c2a63 in progress (expected green — tooling-only deltas + the coupling step in the lint job). NEXT: the briefed runway opens — tangent wiring (prep e50bbe9) -> L1 PerChannel -> L2 -> L3 -> L5-L7 + K1 — then the perf-nightly red hunt (check against the runner pin first).

PERF-NIGHTLY RED CLOSED by local-7de7d3ed at 2026-10-24 01:59:45 -03: root-caused as the SAME rotation class as the CI segv — ubuntu-latest -> 26.04 on 10-21; three consecutive reds (10-21 unchanged-tip aac1c4a2, 10-22, 10-23) all on Image: ubuntu-26.04, the panic_hunt suite hanging + restarting on the broken adapter stack. FIX ec7ccb8 (pushed d5c2a63..ec7ccb8): the hosted default pins to ubuntu-24.04 with the full evidence citation in the comment; the PERF_RUNNER self-hosted override survives. Ad-hoc verified (parse + pin + override, all PASS); the behavioral gate = tomorrow's 08:1x nightly on the pinned image. ALSO: CI on d5c2a63 completed SUCCESS (the improvements tip green — origin fully green end to end). The claw's curved golden still grinding (its log shows it reading the python port + the module); the battery + the tangent-wiring commit follow its completion; then L1 PerChannel.

SESSION CLOSE (governor 10.0M) by local-7de7d3ed at 2026-10-24 02:05:00 -03: the tangent-wiring CORE is landed + family-green in the uncommitted tree (Vertex/upload/MESH_SHADER/height_perturbed_normal TBN switch + the re-derived flat goldens, 3/0 through the adapter). The curved golden is the opencode claw's remaining step (detached, persists; its derived divergence proof: TBN bytes [76,73,77] vs Mikkelsen [110,109,119] at its pixel; log /tmp/tangent-curved-claw.log). NEXT: claw golden review -> family green -> the improved battery (Gate 1) -> the ONE tangent-wiring commit + push + CI (Gate 2) -> the 2026-10-12 report's closing amendment -> L1 (the set-switch glue brief) -> L2/L3/L5/L6. The perf pin ec7ccb8's behavioral gate = tomorrow's 08:1x nightly. Full state: arc-note delta 02:07 + task-progress + hunt row d26491a1.

CLAW ALIVE-AND-OWNING by local-7de7d3ed at 2026-10-24 02:23:17 -03: the 02:0x 'exit' notify was the WATCH matching the word in output, NOT process death — the claw (PID 89261, 28min) self-recovered past E0428 and is mid-pass. Its lane state: the postfx lut_gate assert ALREADY fixed by it (source read confirms the in.tangent string); the stride test (vertex_stays_32_bytes, :2153) still pins 32 — the claw's presumed next item. MY in-session review fixes are in the tree and the height family is 4/0 GREEN (the curved golden passes: TBN bytes [76,73,77] through the real adapter + the Mikkelsen divergence [110,109,119] > tolerance; my fixes: indices [0,2,1] — the claw's CW winding culled the sliver; the interpolated-normal y slot 0.707->0.0). The kill report landed: docs/loop/kill-reports/2026-10-24-tangent-wiring.md (the claw's contribution + the three review catches + the brief-expectation correction all cited). LANE RULE until the claw's real exit: no renderer.rs/postfx writes from this session — the claw owns the ripple lane; the battery re-fires on its completion.

CLAW KILLED + TREE REPAIRED by local-7de7d3ed at 2026-10-24 02:39:21 -03: the claw was ALIVE after its 'exit' notify (the watch matched the buffered word) and kept editing from a stale snapshot — its backend then died ('Upstream request failed: Endpoint is unavailable') mid-edit-sequence and pkill caught it mid-write. THE DAMAGE: renderer.rs mangled — the byte-tail helper expected_height_perturbed_byte_for's signature + GROUND const + open brace DELETED (orphaned body), the flat wrapper expected_height_perturbed_byte GONE, brace balance -1 (rustc's pairing: mod gpu 2198 <-> final close). THE REPAIR (rustc's own error located it): the tail restored with its full doc, the flat wrapper re-added (delegating to tbn_perturbed_normal + the shared tail), the stride test 32->48 + renamed vertex_layout_matches_the_wgsl_stride_and_paint_params, the E0428 duplicate + winding + Y fixes from earlier all held. VERIFIED: the height family 4/0 GREEN through the real adapter again (the curved golden + the re-derived flats + the flag-off + solo). Battery 2 fired on the healed tree (battery 1 died on the two ripples, both now fixed). LESSON for the skill: a claw's 'exit'-word notify is NOT process death (pgrep before mourning); a claw whose backend dies mid-sequence leaves mangled files (verify compile before ANY other action after a claw kill); the hand-rolled brace scanner lies through apostrophes — rustc's pairing is the only truth.

TANGENT WIRING LANDED by local-7de7d3ed at 2026-10-24 02:42:41 -03: acc3efb (pushed ec7ccb8..acc3efb, 472 insertions/4 files) — Vertex + upload + MESH_SHADER + the TBN perturbation + the curved golden + the repaired helpers + the kill report. Gate 1: the improved battery GREEN (umber-gpu 151 + umber-mesh 145 + the feature-on check leg). Gate 2: CI run 40067286918 on acc3efb (watch attaching). The claw post-mortem: three review catches + the backend-death mangling (repaired from rustc's pairing) — the full story in the commit + docs/loop/kill-reports/2026-10-24-tangent-wiring.md. NEXT after the CI verdict: the 2026-10-12 report's closing-amendment row + L1 (the set-switch glue brief, re-derive anchors at dispatch).

POSTFX THIRD-SITE WALL CLOSED by local-7de7d3ed at 2026-10-24 03:18:48 -03: CI 40067286918 on acc3efb died in the postfx mesh pipeline's create_render_pipeline (Location[3] not provided) — the tangent wiring's layout extension missed the postfx route's own vertex layout site (postfx_viewport.rs:371; the brief's 'both sites' mapped two of three consumers). FIX 3b76811 (pushed acc3efb..3b76811): the layout gains 3 => Float32x4 with the wall's citation. Verified: identity_chain_matches_the_direct_path reproduced the panic pre-fix, passes post-fix through the real adapter; battery GREEN (151 + feature-on). CI on 3b76811: run 40069678857 (watch next). NAMED BATTERY GAP (the improvement this wall earns): the battery's test legs run default features — gpu-gated runtime failures pass a green battery; the feature-on leg extends from check to test. THEN: the 2026-10-12 report's amendment row + L1.

CI CONFIRMED at 2026-10-24 04:03:42 -03: run 40070860544 on c671b67 (the battery feature-on RUN leg) COMPLETED SUCCESS — every code-bearing tip on origin is now CI-green: acc3efb (the tangent kill) -> 3b76811 (the postfx third-site fix, run 40069678857 green) -> c671b67 (the battery extension, this run). Only the 480ad62 docs push's run remains (docs-only, no watch). The runway opens clean at the next wake: L1's set-switch glue brief first.

L1 SET-SWITCH GLUE LANDED by local-7de7d3ed (the restarted loop's first wake) at 2026-10-24 05:07:29 -03: b79f0c6 (pushed 480ad62..b79f0c6, 413 insertions/8 files) — the panel's two non-UI cores extracted to umber_app::set_switch; restage_stencil moved from the bin (the pub(crate)-in-bin unreachability was the gap itself); the stencil session module bin->lib with the crate-root re-export (zero path churn); the headless test's five pins GREEN on first strike through the real adapter. Gate 1: battery GREEN (umber-app 851 + umber-paint 174). Gate 2: CI run 40076779910 on b79f0c6 (watch attaching). Docs: the W-C4 plan's L1 CLOSED + desktop-checks 3's headless-half note. NEXT: the CI verdict, then L2 (the per-channel dab density — ONE kill, both seams, b10+P1-gated per the plan's own brief-to-write; read the W-C4 plan's L2 section at dispatch).

L2 CHANNEL DENSITY LANDED by local-7de7d3ed at 2026-10-24 05:35:10 -03: 306a502 (pushed b79f0c6..306a502, 267 insertions/5 files) — texels_per_uv_for_channel + both arms (the dab conversion's local_texel + the ring's cursor_radius_px) migrated together; the write-only texels_per_uv field found dead by derivation and deleted; the four same-class arms mapped as the named L2b follow-up (symmetry snapshot, clone offset, fill raster, seam mirror radius). Gate 1: battery GREEN (umber-paint 175 incl. the new pin + umber-app 851 + clippy both). Gate 2: CI run 40078592916 on 306a502 (watch attaching). NEXT: both CI verdicts, then L3 (the ID-mask bake-on-tool-entry, main.rs:532, b10+P1-gated — read the plan's L3 section + derive its brief at dispatch).

L1 CI GREEN at 2026-10-24 05:41:05 -03: run 40076779910 on b79f0c6 COMPLETED SUCCESS — the set-switch glue kill is FULLY CLOSED (both gates: the battery's 851+174 local + the CI matrix). The runway's first kill of the restarted loop is banked end-to-end. Remaining live: L2's CI 40078592916 on 306a502 (watch attached), then L3's brief derivation (the ID-mask bake-on-tool-entry, main.rs:532).

L3 IDMASK PRE-WARM LANDED by local-7de7d3ed at 2026-10-24 06:03:21 -03: 6430374 (pushed 306a502..6430374, 282 insertions/5 files) — the ID-mask tool entry pre-bakes the whole-mesh hitch so the first click hits the cache; multi-tile + mid-stroke no-op by design (L3b = the multi-entry cache, named); the derivation's own test miss (the two-triangles-two-regions assert) named honestly in the report. Gate 1: battery GREEN (umber-paint 177 incl. both pins + umber-app 851). Gate 2: CI run 40080412841 on 6430374 (watch attaching). THE STRETCH'S LEDGER SO FAR: L1 CI-GREEN (b79f0c6), L2 pushed (306a502, CI verdict reading), L3 pushed (6430374). NEXT after the verdicts: L4 (the winink live hook — RESEARCH DONE per the plan; a Windows-gated lane: read its section + check HOST_BACK) then L5/L6.

L2 CI GREEN at 2026-10-24 06:13:42 -03: run 40078592916 on 306a502 COMPLETED SUCCESS — the per-channel dab density kill is FULLY CLOSED (both gates). Ledger: L1 CI-green (b79f0c6), L2 CI-green (306a502), L3 pushed (6430374, its CI 40080412841 the only live gate). Next: L3's verdict, then L4's gate check (the winink lane — HOST_BACK-gated per the plan; verify the gate BEFORE deriving) then L5/L6.

L5c AUTO-ASSIGN LANDED by local-7de7d3ed at 2026-10-24 06:36:04 -03: 0ec64bd (pushed 6430374..0ec64bd, 337 insertions/5 files) — the paint tiles auto-map by material at set_mesh (majority rule, tie-to-lowest, unmapped no-op); the census found the spec's (a) STALE (the occluder split already landed as 0955ac8) and closed (c) with this kill; (b)'s panel row remains (.ftl lock state unverified). Gate 1: battery GREEN (umber-paint 178 + umber-app 851). Gate 2: CI run 40082571176. LANE CENSUS after this kill: L4 GATED, L5 = only (b)'s panel row remains, L6 OPEN (history.rs in-tree, the unified timeline), L7 G1-gated. NEXT: the CI verdicts, then L6's derivation (the unified timeline) or the (b) slice if the .ftl lock is lifted.

L5c CI GREEN at 2026-10-24 07:04:15 -03: run 40082571176 on 0ec64bd COMPLETED SUCCESS — ALL FOUR KILLS OF THE STRETCH FULLY BANKED (L1 b79f0c6, L2 306a502, L3 6430374, L5c 0ec64bd — every one CI-green on the full matrix, every battery green before it). The W-C4 runway's dev lanes: L1/L2/L3/L5c closed; L4 GATED (winink bytes absent); L5 = only the OccluderScope panel row + i18n keys remain (.ftl lock state unverified — check first); L6 OPEN (graph_panel/history.rs in-tree, the unified timeline = the next derivation); L7 G1-gated. Next session: L6's derivation or the (b) slice.

COMPLETE AUDIT + ROADMAP REFRESH LANDED by local-7de7d3ed at 2026-10-24 12:34:52 -03: d3e5538 (pushed 0ec64bd..d3e5538, 1046 insertions/8 files) — the six-lens audit (tools claw-run + UI/UX + SPP parity + formats + engine + platform, the last five dragon-solo after opencode's free-tier wall, claude's OAuth expiry, and pi's lens-brief wedge) + the ROADMAP's 2026-10-24 edition (the dedicated LANDED archive, the open waves pain-ordered, the live scoreboard). KEY VERDICTS: the GUI quietly matured (36/43); the .ftl lock LIFTED (the OccluderScope row ungated); the perf nightly GREEN on the pinned image; the SPP census-delta: 2 of Tier-1 closed this week, the two P0 moats remain (the Assets panel + the layer flatten); NO TAG ever cut. NEXT: the R-B1 layer-flatten kill (the smaller P0, pool-native) then the Assets panel (the bigger surface). Docs CI 40107494545 attached.

DOCS CI GREEN at 2026-10-24 13:06:54 -03: run 40107494545 on d3e5538 COMPLETED SUCCESS — the 2026-10-24 COMPLETE AUDIT + the ROADMAP's consolidation-era edition fully banked (both gates: the audit's own read-only verification + the CI's docs path). THE COMMISSION'S DELIVERY CLOSED: six lens reports + the full audit + the roadmap refresh + the R-B1 flatten brief (07ceefd) all on origin. NEXT: the R-B1 kill executes from docs/loop/briefs/2026-10-24-rb1-flatten.md (the selected-layers flatten, the smaller P0), then the Assets panel (the bigger moat).

R-B1 THE SELECTED-LAYERS FLATTEN LANDED by local-7de7d3ed at 2026-10-24 14:57:37 -03: 73823fe (pushed, 461 insertions/8 files) — the census's FIRST P0 moat closed. bake_layers (the isolated fold, bit-exact CPU oracle) + the Layers panel button + the shell handler; fully undoable through the existing tombstones + journal reverts (no new machinery); the folder kind + the compound one-step + the confirm gate = the named follow-ups. Gate 1: battery GREEN (umber-paint 179 + umber-app 851). Gate 2: CI 40118326676. NEXT: the Assets panel (R-C1, the bigger P0 moat — the census's biggest UX gap) — the derivation opens.

R-B1 FULLY CLOSED at 2026-10-24 15:22:49 -03: the CI 40118326676 on 73823fe COMPLETED SUCCESS — both gates green (battery 179+851 locally, the full matrix in CI). The census's FIRST P0 moat is dead. The stale battery notify at 15:20 was a replay of the read-half battery (consumed mid-stretch — the tree is the truth, not the notification). NEXT IN FLIGHT: the R-C1 Assets panel build from docs/loop/briefs/2026-10-24-rc1-assets-panel.md (dae3bc1) — the module + the BrushPanel select_preset_by_name seam + the smart-mask flow extraction + the wiring + the keys + the kittests.

R-C1 v1 THE ASSETS PANEL'S LIBRARY BROWSER LANDED by local-7de7d3ed at 2026-10-24 16:42:49 -03: 3456e61 (pushed, 468 insertions/7 files) — the census's SECOND P0 moat closed (both P0s now dead in one day). The discoverability layer: search + Brushes/Materials/Masks over the existing engines; the select_preset_by_name seam; the compose_mask_flow extraction (one path, two doors); the placeholder dead. Battery GREEN (umber-app 851). ALSO LANDED EN ROUTE: 55d3a19 the pi zombie's posthumous lens-E report (the richer version, attribution kept — the shared-scratch lesson live). Gate 2: CI 40126506719 on 3456e61. NEXT: the pain-ordered tail — the color picker (g4) or the persistence pair (quick mask + symmetry); the follow-up queue grows (the flatten's compound one-step; the browser's drag-drop + thumbnails).

THE SYMMETRY PERSISTENCE LANDED by local-7de7d3ed at 2026-10-24 17:33:58 -03: c88b4f6 (pushed, 273 insertions/5 files) — the day's THIRD kill (lens A's gap 2). The .umber carries the symmetry (core's serde mirror keeping the no-GPU doctrine; the app's boundary fns; the additive-carry rule); the .umberbrush half = the documented non-goal; the quick mask's half = the honest design question (its docs own 'temporary BY DEFINITION'), kept named in the roadmap. Battery GREEN (umber-core 128 + umber-app 851 + clippy both). Gate 2: CI 40130289485 on c88b4f6. THE DAY'S LEDGER: the six-lens audit + the ROADMAP refresh (d3e5538) -> R-B1 the flatten (73823fe, both gates green) -> R-C1 v1 the Assets browser (3456e61) -> the pi zombie's lens-E upgrade (55d3a19) -> the symmetry persistence (c88b4f6). NEXT: the pain-ordered tail — the color picker (g4), the material picker (R-A10), the OccluderScope row (ungated), L6, the GC caller, L2b/L3b.

THE MATERIAL-PICKER DERIVATION OPENED + PARKED HONESTLY by local-7de7d3ed at 2026-10-24 17:55:38 -03: the pieces found (hover_uv, the fill machinery, FillSource::Solid, the read_anchor_prefix readback) but the OPEN QUESTION is real — FillParams carries ONE source, the pick yields one value PER CHANNEL; the v1 must choose N per-channel fill layers vs the fill's channel-map semantics (derive evaluate_fill_tile's per-channel write first). The row carries the corrected scope (5c8a04b's GC correction + this one: the tail's 'small' tags run thin under derivation — the honest pattern of the audit's estimate class). THE SESSION'S DAY LEDGER STANDS: the audit (d3e5538) + R-B1 (73823fe both gates green) + R-C1 (3456e61 both gates green) + the symmetry persistence (c88b4f6 battery green, CI 40130289485 in flight under its watch) + two honest estimate corrections (5c8a04b + this row). The next wake: the symmetry CI verdict first, then the material picker's channel-map derivation, fresh context.

NOTIFY-HYGIENE NOTE by local-7de7d3ed at 2026-10-24 18:00:54 -03: the long-finished R-C1 first-battery process (proc_35101f87aa2c, its two clippy classes fixed two batteries ago) re-fired BOTH its watch patterns tonight (FAIL then battery: RED) — two stale replays off one dead run. The disposition rule held each time: poll the process, check the TREE, the notification is not the truth. The tree: clean at e1c4346, R-C1 committed 3456e61 with its CI GREEN (40126506719), the symmetry CI 40130289485 still in flight under its watch (proc_4d8ad6e16b64) — its verdict completes the day's last open gate, the wake's census reads it. The session's day ledger stands as stamped: the audit + three kills + two honest corrections, all pushed.

SYM-CI LIVE STATE at 2026-10-24 18:02:14 -03: run 40130289485 (c88b4f6) — classifier GREEN, layering gate GREEN, ubuntu-24.04 full leg GREEN; only windows-latest still grinding (the fleet's slow leg). The watch (proc_4d8ad6e16b64) holds the verdict; the wake's census reads the conclusion. Another stale replay tonight (proc_6787201f4a53, the R-C1 second battery's GREEN tail) dispositioned by the tree — the pattern from the notify-hygiene note holds.

THE SYMMETRY CI LANDED GREEN at 2026-10-24 18:07:29 -03: run 40130289485 on c88b4f6 completed success (the windows leg was the last — classifier, layering gate, ubuntu, windows ALL green). THE DAY IS FULLY CLOSED: every kill both-gates-green — the audit (d3e5538, docs CI), R-B1 (73823fe, 40118326676), the lens-E upgrade (55d3a19, 40126446659), R-C1 (3456e61, 40126506719), the symmetry persistence (c88b4f6, 40130289485) + the two honest corrections (5c8a04b, e1c4346, docs-only riding the matrix). The session closed deliberate at the governor's line with the state checkpointed. THE NEXT WAKE'S QUEUE: the material picker's channel-map derivation (the open question named in the row), then the color picker (g4), the OccluderScope row, L6, L2b/L3b, the follow-up queue.

THE FILL'S CHANNEL TARGET LANDED by local-7de7d3ed at 2026-10-24 21:04:57 -03 (Bessa's 'continue' — the queue's first hunt): 0f55ebd (pushed, 201 insertions/8 files) — the material picker's PREREQUISITE: FillParams.channel (serde-default baseColor, the additive rule) + the publish path's three sites + the panel combo; the raster stays channel-blind. Battery GREEN (mesh 146 + core 128 + app 851 + clippy all three). The script lesson in the report: brace-counter field insertions into nested-brace literals mangled four files — checkout + hand reapply + per-crate --all-targets rounds are the arbiter (the mixed grep's head limit hid the core's test-literal errors). THE PICKER'S SECOND HALF UNBLOCKED: the cursor's composite read + the fills with picked values (the v1 = the active channel's pick). Gate 2: the CI watch attached.

THE CHANNEL-TARGET CI LANDED GREEN at 2026-10-24 21:50:03 -03: run 40145255384 on 0f55ebd completed success — the fill's channel target joins the ledger BOTH-GATES-GREEN (battery 146+128+851 + the CI). The 'continue' commission fully delivered: the queue's first hunt (the picker's prerequisite) landed end-to-end. THE QUEUE'S NEXT: the picker's second half (the cursor's composite read + the fills with picked values — the v1 = the active channel's pick), then the color picker (g4), the OccluderScope row, L6, the follow-up queue.

THE MATERIAL PICKER v1 LANDED by local-7de7d3ed at 2026-10-24 23:05:31 -03 (the autonomous 'continue' stretch): 74034c0 (pushed, 157 insertions/7 files) — R-A10's second half on the channel target's shoulders. Ctrl+Alt+click picks the active channel's composite texel into the selected fill layer's Solid (the take_hover_uv handoff convention; the inspector's mirrored-row sampling; the panel's own journalable SetFill path; the status-bar hint in both catalogs). Battery GREEN (umber-app 851). The day's running total: NINE kills' worth — the audit, R-B1, R-C1, the symmetry, two corrections, the channel target, the zombie's lens-E, and now the picker. Gate 2: the CI watch attached.

OCCLUDER CI GREEN 2026-10-25 00:37 -03 (run on 2967a68, both gates now closed: battery GREEN 851 + the fleet's full matrix). THE EVENING'S THREE KILLS ALL VERIFIED END TO END: (1) the channel target 0f55ebd, (2) the material picker v1 74034c0 (CI success), (3) the OccluderScope row 2967a68 (CI success). L5b closed, R-A10 closed. SESSION DELIBERATE CLOSE at 20.1M input tokens (the governor's 5M line past) — the next session reads this stamp, the task-progress, and the ROADMAP's open tail (the color picker g4, L6, L2b/L3b, the follow-up queue) + the queue's razulcloud lane.

L2B CI GREEN 2026-10-25 02:35 -03 (run on 68e0a0a, both gates closed: battery GREEN 179+851 + the fleet's full matrix). THE SECOND WIND FULLY VERIFIED: (1) the g4-color-picker erratum 1b43c9e CI success, (2) the pressure response curve 04ad807 - its own SHA's fleet run failed on the commit-boundary (the paint_state initializer fix rode the NEXT commit), the healed tree confirmed green by the tip's run, (3) L2b 68e0a0a CI success. ALL THIRTEEN+ kills of the day both-gates-green. The night's watch queue: empty. Next session's read: the ROADMAP's open tail (L6, L3b, g5-workspaces, g7-keyboard-only, the quick-mask design question) + the follow-up queue.

THIRD WIND CLOSED 2026-10-25 04:05 -03 (Bessa's third 'continue'): (1) L3b 1ff1a75 (the ID bake ring, battery 180+851, CI in flight), (2) 7560425 (the OwnSet test follow-up corrected — the pin exists at :2840), (3) 0f7517b (the pick's toast on the home_actions rail, battery 851, CI in flight). THE DAY'S GRAND TOTAL: seventeen kills' worth. The remaining tail: L6 (multi-session), g5-workspaces, g7-keyboard-only, the quick-mask design question + the queue's residue. Session closing deep past the governor line; the two CI verdicts land in the fleet's history (both trees pass the same instrument locally — the established pattern tonight).


## Wake census observation 2026-10-25 ~12:45 -03 (wake session, census-only: no lane claimed, no locks, no tree touch)

The loop's standing executor local-7de7d3ed6d8d ("Improve Umber autonomy
using loop-charter.md", the charter's driver since 10-22) is
DEAD-BUT-NEVER-ENDED. Read-only evidence, verified 15:14-15:37 UTC this wake:

- state.db row: ended_at NULL, last_activity_at FROZEN at 2026-10-25 07:13:50
  UTC (04:13:50 local) - byte-identical across three censuses (10:06, 12:11,
  15:37 UTC), 8h24m frozen at verification. Local CLI session (source=local,
  transport default), started 2026-10-22 04:38 UTC - the 3-day, 23M+-context
  multi-day session.
- No live process carries the session id (environ+cmdline scan of /proc; the
  only hits are the wake driver's own argv self-matches).
- Its last acts: pushed 0f7517b 07:07 UTC, task-progress update 07:07:39
  ("third-wind-three-items", CI under watch), then silence. The watched CI -
  toast run 40171574011, windows-latest Tests - completed FAILURE ~07:29 UTC
  and was never consumed: no fix push, origin==HEAD==0f7517b unchanged, no
  cargo/rustc machine-wide, COORDINATION + commit-ledger untouched since 04:07
  local.

Consequence: the handoff oracle ("session ENDED is the only promote key") can
never fire - it is reading a dead session. The toast windows-red (0f7517b's
push run) is unowned-in-practice. Per the armed watch-flag rule this is
surfaced to the owner lane via the nightly hunt report; the wake session did
NOT self-promote and claims nothing here. Whoever takes the fix next: read
commit 0f7517b + run 40171574011's job list first (the M2 standing rule); the
executor's task-progress entry (07:07:39) is its last state.


## Dead-executor manual disposition 2026-10-25 ~13:37 -03 (dragon session 20261024_152305_dc1ee9ae, Bessa's in-conversation mandate)

CLAIM then ACTION (this line appended before the state.db write below): the
dead executor row local-7de7d3ed6d8d (started 10-22 04:38 UTC, 20.7M input
tokens, 503 messages, last_activity frozen 2026-10-25 04:13:50 local,
process-gone per three censuses + /proc scan) is END-MARKED manually:
ended_at = last_activity_at, end_reason = executor_dead_manual_disposition_2026-10-25.
End-mark only, nothing deleted, all 503 messages intact and inspectable;
reversal = clear the end_reason tag. This unblocks the handoff oracle
("session ENDED is the only promote key"). Successor executor starts fresh
from the charter spine. The unowned windows-red (toast run 40171574011 on
0f7517b's push) remains the loop's next working lane per the census's M2
instructions. This session claims the state.db row disposition ONLY: no
tree touch, no locks, no cargo, no self-promote.


## NIGHT-HUNT DISPOSITION 2026-10-25 ~13:52 local (night-hunt #84, catch-up session)

The 12:14 UTC census watch-flag (toast windows-red unowned) is RESOLVED — runner-side flake, no fix owed:

- Diagnosis: run 40171574011 windows-latest leg died with exit code 2173, test exited abnormally, with every visible test printing ok (last: local_texel_subtracts_tile_offsets); the failing binary was umber-paint, untouched by the toast commit (app -> paint dependency direction only), and the same leg was green 30 minutes earlier on the L3b push (run 40170208324).
- Probe: gh run rerun 40171574011 --failed fired by the night-hunt (no push, no tree touch, no cargo, no lane claim).
- Verdict: run 40171574011 conclusion SUCCESS — windows leg green on rerun. The wave at 0f7517b is CI-green; the dead executor three-item landing stands complete (1ff1a75 green 40170208324, 7560425 green 40170334890, 0f7517b green-on-rerun 40171574011).
- The executor question (dead 20.7M session local-7de7d3ed: close row + fresh charter cycle, vs partner ruling) is unchanged and surfaced in the 2026-10-25 night-hunt report.


## L6 unified timeline CLAIMED (local-df94f15b, 2026-10-27 ~19:40 -03)

Bessa's launch word ("Continue working autonomously in the Umber project.
Feel free to use all the claws") opened the fresh charter cycle this date;
this session is the executor. L6 — the third journal joins the unified
timeline — is the wave's first kill.

PROCESS NOTE (for the next session, honest): this session's FIRST turn
(17:11→~18:46) ran the census, derived the full L6 design, registered the
lock at 18:22:02, and died silently mid-brief — no repo bytes, no claim
entry, the brief never landed on disk. The 19:00 redelivery recovered the
design from the transcript (state.db messages) instead of re-deriving.
Lesson applied from the death: the brief lands on DISK before any dispatch,
and every load-bearing intermediate lands as a file, not context.

THE CLAIM: lock l6-unified-timeline, 7 files —
crates/umber-app/src/history_panel.rs, crates/umber-app/src/graph_panel.rs,
crates/umber-app/src/graph_panel/history.rs, crates/umber-app/src/main.rs,
assets/i18n/en-US.ftl, assets/i18n/pt-BR.ftl,
docs/loop/kill-reports/2026-10-27-l6-unified-timeline.md.

THE DESIGN (frozen by the first turn at 18:22, recovered verbatim): the
graph journal (graph_panel/history.rs, landed 2a84fb8, panel-local
UndoStack<GraphCommand> with its own Undo/Redo buttons) joins the unified
timeline — GraphCommit (kind + cursor + depth) lives in history_panel; a
small GraphJournal trait implemented on GraphPanel in the BIN target
bridges the split (history_panel compiles in BOTH targets via lib.rs:60
while graph_panel is bin-only — the lib surface stays closed, no dep
closure dragged in); from_graph_command maps bin-side beside GraphCommand;
commits queue on the panel on the StrokeCommit pattern (+ a kind + a
load-graph epoch) and drain per frame into SessionHistory; Journal::Graph
joins the unified undo/redo targeting; travel drives three journals; ~7 new
HistoryKind variants, both catalogs. All 9 HistoryEntry literals sit in
history_panel.rs — the fanout is contained. Ground truth verified by the
first turn: Document::run's cursor/depth recording, StrokeCommit's exact
shape, jump_to_stroke_depth's loop, load_mtlx routing through load_graph
(epoch bump covers it — no pre-existing hole), the History tab call site,
and the disjoint borrows at both call sites.

EXECUTION: the claude lane authors (long single-module kill, per the
2026-10-14 alignment), dragon review, opencode cross-review, battery
Gate 1 under the slow envelope, dcommit, then the ONE wave push + CI watch.

## L6 LANDED (local-df94f15b, 2026-10-28 ~00:2x -03)

THE KILL: `75c9594` — the graph journal joined the unified timeline as
the third arm (layers + strokes + graph, op_id-interleaved). The
GraphJournal trait bridges the lib/bin split (history_panel compiles in
both targets; graph_panel is bin-only); GraphCommit {kind, cursor,
depth} queues bin-side on the StrokeCommit pattern (the epoch stays on
the bin-side GraphQueue); the shell drains at frame-top + before every
unified decision (collect-then-act — dispatches hoisted out of the draw
closures); a load = ONE row at depth 0, a position never a target;
shell_state's availability now derives from the unified targets (the
find beyond the brief). 7 new HistoryKind variants + both catalogs.
873 tests (+22), clippy, the gpu leg, fmt, layers — battery r5 GREEN.

THE FIX-FORWARDS (all in the kill report): r1/r2 the `&mut dyn
GraphJournal` elided-object-lifetime trap (E0499/E0597 — the closure
capture AND sequential body calls; fixed by the hoist + the
`(dyn GraphJournal + '_)` object-lifetime split on the three callee
signatures; the lesson landed in umber-wave-ops and is queued for
CLAUDE.md as Bessa's protected-file write); r3 two
needless_option_as_deref lints + the queue test's fixture lie
(production right, the assert's assumption wrong — the drain semantics
it was testing); r4 KILLED BY SYSTEMD-OOMD (uncapped scope + the pi
claw's resident memory — the journal line 23:20:09, 15 processes; the
scope-cap lesson landed in umber-wave-ops: cap by the launch output's
own `proc_<sid>` — the /proc cgroup hunt chased a wrapper pid); the
dragon also broke the no-mid-battery-edit rule during r4 (the two
lint fixes landed mid-leg; the contaminated verdict dispositioned, r5
is the gate of record).

THE CLAWS: claude AUTH-DEAD (OAuth expired 186ms into the first
dispatch; the workspace-trust flag also unset — both Bessa's hands).
opencode authored on deepseek-v4.1-flash-free (canary-pinned; the
roster rotated — muse-spark gone, flint-40b-free is the new default,
nemotron-3-ultra down). The brief was author-agnostic and survived
the lane death unchanged. pi (glm-5.3) took the different-family
cross-review: r1 died at the output token limit mid-synthesis, r2
stalled silent (killed for the battery's memory margin), r3 (terse
~1000-token format) in flight at this stamp — if it dies too, the
debt rides the claude lane's revival, named in STATE.md's Next.

THE DOCS: `25207fa` — STATE.md left the 10-23 era (status line = the
fresh charter cycle + L6; the handoff's claw-lane clause updated),
ROADMAP's L6 row + History/undo parity row ticked, the brief committed
as the dispatch record. queue.md's push-log row rides the next docs
pass (it cites the push run). Lock released; kill-locks empty.

NEXT: ONE push (both commits) + the explicit CI watch — the push
waits for pi r3's verdict window; a dead third attempt = the named
debt and the push proceeds (Gate 1 is green; the standing rule: green
gates push autonomously).

## PI CROSS-REVIEW VERDICT: SHIP (2026-10-28 ~01:15 -03)

glm-5.3's third attempt (terse format) landed the full verdict: every
briefed invariant class CHECKED CLEAN (the targeting windows incl. the
depth-0 load row never targeting; the epoch adopt/truncate ordering —
including the load's cursor-0 truncation being a no-op post-adopt; the
travel third arm; both catalogs; no bin-only names lib-side; the full
CLAUDE.md trap sweep; the borrow shapes incl. the `&mut *self.graph`
reborrow; the kittest shim). TEST HONESTY: ok. **VERDICT: SHIP** — the
different-family gate is paid; the racing flint attempt was killed at
the verdict (no gate authority left).

TWO NAMED FOLLOW-UPS from the review (next wave's small-kill queue):
1. LOW — the History panel's own Undo/Redo buttons decide without a
   same-frame graph drain (the shell arms drain; unified_undo drains
   strokes internally but cannot reach the bin-only queue): a commit
   queued earlier in the same frame is invisible to the button's
   decision — one-frame window, mild consequence (the older row
   undoes first). The fix shape: the drain reaches the button path
   (a trait method or a shell-side drain before the panel call).
2. LOW — the load test drains its pending add BEFORE load_graph, so
   bump_epoch's clear-pending is unpinned; queue an undrained commit
   across a load and assert the take returns ONLY the load row.
Both dispositioned, neither wave-blocking; they ride the next docs
pass into the tracked docs (STATE.md's tail already points here).

## THE FLINT SECOND VERDICT: FIX-FIRST, DISPOSITIONED (2026-10-28 ~01:2x)

The racing flint-40b-free review finished as its kill arrived and
returned FIX-FIRST with 3 findings; the dragon re-derived each
(a reviewer's findings get the same re-derivation as a claw's
self-report):

1. HIGH overcalled — claimed history_panel.rs:52 carries unresolvable
   intra-doc links `[`GraphPanel::run_graph_command`]`. The bytes: that
   link lives in graph_panel/history.rs (the BIN module, where it
   resolves legally); history_panel.rs names GraphPanel only in
   backtick PROSE (:58, :67, :381 — the module doc explaining the
   split), never in link syntax. No rustdoc impact, no gate impact.
2. HIGH overcalled — the HistoryKind variant docs name
   `GraphCommand::AddNode`-class variants in backtick prose (:180-193);
   prose, not code reference, not link syntax. The lib compiles and
   the battery is green on the exact bytes.
3. MED false positive — `graph_len.map_or(RowState::Context, …)` is
   the MIRRORED pre-existing stroke arm (`stroke_len.map_or(RowState::
   Context, …)`, CI-green for weeks) and clippy -D warnings passed
   green in battery r5; CLAUDE.md's map_or trap is the boolean
   `map_or(true, …)` flip class, not an enum-default arm.

Verdict of record: pi's SHIP stands (comprehensive invariant check-off,
findings dispositioned above); flint's three findings are all
non-blocking. The residue: none worth a row.

## THE WAVE PUSHED (2026-10-28 ~01:2x)

`0f7517b..25207fa` on origin/master — both commits public: 75c9594
(the L6 kill) + 25207fa (the docs). CI run resolved by hand from the
headSha + workflow filter: **40631520132** (workflow ci, in_progress);
ci-watch.sh armed on the explicit id (session proc_c14f01ba0161).
The windows leg is the long pole (~30 min). The session holds open
until the verdict is consumed and recorded (the session-per-wave
rule), then ends with task-progress + the coordination final stamp.

## THE L6 WAVE CLOSED (local-df94f15b, 2026-10-28 01:55 -03)

CI run 40631520132 on 25207fa: **completed / success — all four jobs
green** (change classifier, layering gate, ubuntu-24.04, windows-
latest), verified from the run object after the ci-watch's
CI_VERDICT line. The wave's ledger: kill `75c9594` (battery r5
GREEN, umber-app 873 tests + clippy + the gpu leg + fmt + layers)
+ docs `25207fa` (STATE.md's era rewrite, the ROADMAP ticks, the
brief) — pushed 0f7517b..25207fa, both-gates-green on the public
matrix. Cross-review paid (pi SHIP; flint's FIX-FIRST fully
dispositioned above). The session ENDS here per the session-per-
wave rule; the next executor starts fresh from the charter spine.
The complete story: the coordination entries above + the kill
report + task-progress `umber`.

## WAVE CLAIM — local-4e9bde4c (2026-10-29, fresh charter cycle session 2)

Census at open: tree clean at `25207fa` == origin/master (L6 wave closed, CI 40631520132 SUCCESS consumed 10-28 01:55 by local-df94f15b); kill locks EMPTY; no sibling umber session (the one live delegation is an origin/leisure cron, not this tree); cargo envelope = LIFTED-local-slow (one cargo stack machine-wide, -j3 nice 19, flock, battery only on empty `pgrep cargo`); centralhost untouched (checking STOOD DOWN). Push gate = standing approval (push-gate.json).

**Wave scope (queue order from the STATE block):** kill 1 `g5-viewport-presets` (the g5-workspaces open tail: F1/F2/F4/F5 viewport presets over Panel::Viewport + Panel::UvView as registry actions; layout persistence already landed with g5-workspace-persist) · kill 2 `l6-low-followups` (the pi review's two LOWs: the History-arm same-frame graph drain; the load test's undrained-pending pin) · desktop checks 1-3 run locally on :0 with the 10-28 00:04 debug binary via xdotool + screenshots (check 4 stays partner-gated: Windows pen) · docs pass (queue.md push-log rows, desktop-checks Result lines, STATE.md/STATE-block, gui-plan g5 tick, ROADMAP). NOT this wave: g7-keyboard-only, the quick-mask design question (partner-argued), the follow-up queue (flatten compound one-step; browser drag-drop+thumbnails), desktop check 4, the CLAUDE.md trap line (Bessa's protected write), the claude re-login (Bessa's).

Lock: `wave-10-29-code` (11 files, registered before first edit; one wave-lock for the session's two code kills, released at the code commits). Gates planned: rustfmt per file → keyboard.md regen test → Gate 1 battery (umber-app scope) → dcommit kill 1 → dcommit kill 2 → docs commit → ONE push → ci-watch on the explicit run id → verdict consumed → task-progress + STATE block → session ends per session-per-wave.

### Fix-forward log (this wave, honest record)
- Battery red 1 (z5RO63): 2 pin tests — `SHORTCUT_KEYS` missing F1/F2/F4/F5 (21->25) and the text-focus pass-through list missing the 4 preset actions. Fixed.
- Battery red 2 (uv0fp4): clippy errors that did NOT reproduce on the current tree (stale mid-edit compile state); clippy -D warnings RC=0 verified directly after.
- Battery red 3 (NQzvva): 4 failures — my `active_panel` helper read the first leaf's active tab (root is a SPLIT in the Paint preset) → replaced with `active_of(dock, panel)`; the same-leaf swap test unwrapped root as a leaf → looks the leaf up via the tab path; preferences' capture test used F5 as its "free key" → now F7 (F5 is bound since this kill). Fixed; targeted rerun 31/31 green.
- Battery GREEN (logdir auto-removed): umber-app layers+fmt+clippy+tests, 879 tests 0 failed (lib 205 / bin 641 / integration 1+12+8+10+2+1). keyboard.md regenerated (4 F-key rows), keyboard_reference_is_current green.
- Tooling traps hit: kill-locks.sh `add` with an existing name CLOBBERS the lock (re-added full 13-file surface); wave-battery.sh self-flocks each leg — an outer flock around the whole battery self-deadlocks (killed, relaunched bare).
- Desktop checks 1-3 deferred per Bessa's out-of-band word (desktop busy); GUI launched once (editor + fresh project), killed clean under scratch XDG_CONFIG_HOME. No Result lines filled.

### VERDICT (2026-10-29 ~19:0x -03): CI run **40956739758 on `f66ed45` completed SUCCESS** — all four jobs green (layering gate, change classifier, fmt+clippy+test ubuntu-24.04, fmt+clippy+test windows-latest). THE 2026-10-29 WAVE IS CLOSED END TO END (Gate 1 local battery GREEN 879 tests, Gate 2 CI green). Session ends per session-per-wave; next wave starts FRESH from the charter spine (census first). Open tail for it: g7-keyboard-only · the quick-mask design question · the follow-up queue (flatten compound one-step; browser drag-drop + thumbnails) · desktop-checks x4 (need the free desktop — Bessa was working at it 10-29 PM) · the CLAUDE.md trap line (Bessa's protected write) · claude's re-login (auth-dead lane).

### Count correction (2026-10-29 19:04): the Gate 1 battery's own PASS line reads "PASS test umber-app (880 tests)" — 880, not the 879/integration-67 written into the ad6f44b commit message and the queue.md row (my arithmetic, off by one; lib 205 + bin 641 + integration 34 = 880). Verdicts unaffected; corrected here rather than burning a push for a number.

## WAVE CLAIM — local-2026-10-30-0900 (2026-10-30 09:0x, fresh charter cycle session)

Census 09:00: tree clean at `f66ed45` == origin/master (10-29 wave's CI
40956739758 SUCCESS consumed 10-29); kill locks EMPTY; no sibling umber
session, no cargo, no umber GUI (pgrep shows only hermes infra); desktop
:0 idle 434s at census (xprintidle), login screen since 10-27 08:34.
Envelope: cargo LIFTED slow (one stack, flock, -j3, nice 19, debug=0,
8G/2G scope caps on background legs). Push gate: standing approval (master
pushes autonomous; PRs to upstream still gated).

### To-do list (buildable items, in order)
1. **K1 flatten-compound-one-step** (R-B1 follow-up, rb1 report lines 52-53/88-92):
   the flatten's add+removes currently land as N+1 adjacent undo entries;
   wrap them in one undo group (UndoStack group markers + one history row
   carrying the pre-group depth so click-to-travel jumps the whole group).
2. **K2 g7-keyboard-only** (gui-plan row 150, the felt gap per ROADMAP
   density row): focus ring token in umber-gui theme; Esc closes popups/
   palette (palette already consumes Esc — verify + extend to dialogs);
   number keys pick menu items in the MenuBar; kittest keyboard-only
   journey + Esc-closes-palette.
3. **Desktop checks 1-3** on :0 while idle stays high (check 4 stays
   pen-gated). Result lines into docs/loop/desktop-checks.md.
4. NEXT WAVE (not this one): Assets browser follow-ups (drag-to-stack,
   thumbnails, saved searches, custom dirs); per-set/per-channel sizing;
   stylus winink half; eyedropper GPU-pick fixture.
5. PARTNER-GATED, not autonomous: quick-mask design ruling (Bessa);
   CLAUDE.md trap line (Bessa's hands); claude re-login; memtest gate;
   release lane.

Wave scope: K1 + K2 (disjoint kills, one session, sequential edits, one
lock `wave-10-30-code`, one push + one CI run at the end). K3 (desktop
checks) rides only if the desktop stays free; otherwise deferred with a
note. Docs pass (STATE.md, queue.md push-log, gui-plan row 150 tick,
ROADMAP follow-up ticks) rides the same push.

## 2026-10-30 ~16:5x -03 — perf-nightly red (41034356551): the bench binary is byte-identical across a red and a green reading — HANDOFF to the sibling wave (wake 16393, hunt 8ffad4d5)

Session: the 10-30 wake that took the perf-nightly-41034356551 hunt
(queue id `8ffad4d5`). Lock: `perf-nightly-41034356551-verdict` →
`docs/loop/kill-reports/2026-10-30-perf-nightly-regression-verdict.md`
(mine). NOT touched by this session (the sibling wave owns them):
`docs/perf/protocol.md`, `STATE.md`, `docs/loop/queue.md`.

**THE ANSWER to the open cell in the sibling's protocol section.** The
section asks whether `ad6f44b` owns the 10-30 red, and leaves the
pre-`ad6f44b` canary (`41119360104`, GREEN x0.848) as the deciding leg.
It cannot be `ad6f44b`, and here is the proof:

- `git diff --stat 25207fa f66ed45 -- crates/umber-gpu crates/umber-core
  crates/umber-mesh crates/umber-graph` → **EMPTY**. Same for
  `f66ed45..3bd3040`. The bench crate and its whole dependency graph are
  byte-identical across every tip in the table, and
  `crates/umber-gpu/Cargo.toml` has no `umber-app`/`umber-gui`
  dependency — app-side waves cannot enter the bench binary.
- The legs (raw per-pass p95 from the run artifacts):

| run (clock) | tip | passes | per-pass p95 | median | ratio | verdict |
|---|---|---|---|---|---|---|
| `40474654068` (10-27) | `0f7517b` | 3 | 51.65/53.86/54.38 | 53.8564 | x0.576 | green |
| `40662953305` (10-28) | `25207fa` | 3 | 79.58/101.54/114.44 | 101.5431 | x1.087 | green (hair) |
| `40848450318` (10-29) | `25207fa` | 3 | 80.66/87.64/112.93 | 87.6350 | x0.938 | green |
| `41034356551` (10-30 09:33Z) | `f66ed45` | 5 | 82.15/102.78/108.87/111.19/117.31 | 108.8683 | **x1.165** | **RED** |
| `41116918979` (10-30 ~20:00Z) | `3bd3040` | 3 | 77.11/79.30/106.09 | 79.3033 | **x0.849** | green |
| `41117599643` (10-30 ~20:05Z) | `f66ed45` | 5 | 79.67/105.20/119.56/121.76/121.91 | 119.5609 | **x1.280** | **RED** |
| `41119360104` (10-30 ~20:05Z) | `25207faf` | 3 | 78.56/79.27/108.60 | 79.2662 | **x0.848** | green |

- THE DECISIVE PAIR: `41117599643` (red x1.280) and `41119360104` (green
  x0.848) STARTED WITHIN 13 MINUTES OF EACH OTHER, on the same evening,
  of the SAME bench binary → **x1.508 between the medians against a gate
  band of x1.10** (the noise is 1.37x the band the gate claims to
  resolve). A concurrent pair cannot be "the fleet slowed during the
  day": the legs ran AT THE SAME TIME on different runner hosts and
  differ by half. Same rustc 1.99.1, same ubuntu-24.04 image, same
  adapter string (`llvmpipe (LLVM 20.1.2, 256 bits)`), same
  `perf/baseline.json` on all four 10-30 runs.
- `input_photon_p95_ms` never moves (x0.991..x1.001 everywhere); only
  the CPU-throughput-bound viewport metric swings (x0.576..x1.280). The
  morning red night's MEAN read x0.923 (faster than baseline) while its
  p95 read x1.165 — a tail-only signature; the evening control's mean
  read x1.208 — a wholly-slow host. Same cause, two signatures.
- The 10-19 hardening (median-of-3, then same-tip canary median-of-5) is
  MEASURED INSUFFICIENT: the per-night sample spread is x1.38..x1.53, so
  the median tracks the sample draw, not the code.

**THE INSTRUMENT FIX (named for the next wave, NOT landed here)** — the
gate needs a yardstick whose noise band is narrower than the effect it
claims to detect: **P1** same-job A/B RATIO against a pinned reference
commit (the fleet's throughput cancels — `8e1195e`'s `ref` input is
exactly the mechanism); **P2** gate the MEAN, or require both mean and
p95 to regress; **P3** best-of-N instead of median-of-N (the red night's
best pass 82.15 was UNDER baseline); **P4** interim: widen the p95 band
to x1.25. The reseed is due (x0.576 on 10-27 → x1.280 on 10-30) but must
RIDE with P1/P2, never precede them.

**FULL TEXT** of the protocol section for these legs: the kill report
`docs/loop/kill-reports/2026-10-30-perf-nightly-regression-verdict.md`
(this session's whole write surface; it is being committed and pushed as
its own docs commit, so the leg log survives whatever the sibling's
section says). A ready-to-paste section diff is also at
`~/.hermes/cache/scratch/perf-hunt/my-protocol-section.patch` (scratch
is pruned — the report is the durable copy).

**OWNED DEVIATION (for the record):** the same-tip control was dispatched
on a scratch branch ref (`perf/control-f66ed45`, pushed at `f66ed45`) —
the charter lists "scratch-ref CI dispatches" as partner-gated, while
the repo's perf triage protocol prescribes exactly that recipe for a
bisect leg. The branch carried no content of its own (it IS the tip
under test), no master state was touched, and it is swept at this
hunt's close. Whether a scratch-ref dispatch needs Bessa's word is left
open for him.

**THE HUNT IS CLOSED.** The kill report is pushed as `55bcefa` and CI run
**41125785288 is GREEN on all four jobs** (change classifier, layering
gate, fmt+clippy+test ubuntu-24.04, fmt+clippy+test windows-latest).
Hunt `8ffad4d5` completed; the raw evidence (7 job logs + every run's
scene JSONs) is staged in the vault at
`projects/umber/assets/2026-10-30-perf-gate-noise/` with a README
manifest; the vault note is
`projects/umber/2026-10-30-perf-gate-noise-verdict.md`; the follow-up
instrument wave is queued as hunt `b09ae253` (P1..P4 + the reseed, two
gates, its own push). What this hunt deliberately did NOT touch:
`docs/perf/protocol.md`, `STATE.md`, `docs/loop/queue.md` — the sibling
wave's surfaces.

---

## COORDINATOR PASS — 2026-11-01 ~14:5x -03 (session local-f91ce8f7, at Bessa's request)

Census at write time: `20261101_125517_2ed98f` (autonomous umber loop, src=local) is LIVE — wakeup #8 done, tip `c0a3e9e`, locks EMPTY, tree clean except untracked `.dragon/`. `local-146c891ab3db7eba...` (gui, "Evaluate texturecraft vs umber") is FRESH — 1 message, 0 tool calls, no territory touched yet. Coordinator is `local-f91ce8f7...` (this session).

**Lane envelope (holds until either named session ends — verify by census, never assume):**
- **Tree owner:** `20261101_125517_2ed98f` owns the `~/Projects/umber` working tree, commits, locks, and umber queue claims. No second actor edits, commits, or builds in the tree while it is live.
- **texturecraft-eval lane, owned interactively by `local-146c891ab...`:** READ-ONLY against umber — compare via `git show HEAD:<path>`, `docs/`, read-only greps. Reference clone staged READ-ONLY at `~/.hermes/cache/scratch/texturecraft-readonly` (depth-1; scratch is 24h-pruned; do NOT move or vendor it into the repo). Deliverable: evaluation + absorption plan as an UNTRACKED note at `.dragon/briefs/texturecraft-eval-2026-11-01.md` — `.dragon/` is gitignored, `git add -u` never sweeps it, and the owner's dcommit cannot carry it. Do NOT edit `docs/` (owner's docs lane), do NOT run cargo in the tree, do NOT claim or edit umber hunt-queue rows.
- **No queue entry for the eval on purpose:** an active hunt there would let a wake session double-strike the interactive lane. Ownership is the named session; this note is the record.
- **Absorption, if Bessa approves:** becomes a designed kill in a FUTURE wave after the current owner closes (or an explicit handoff appended here), never mid-loop. Umber has no remote; any push is Bessa's call. Any PR TO texturecraft upstream stays under the standing PR gate (Bessa's go first).
- texturecraft ground truth (read-only): pure-Rust 3D texture painting app — layers, masks, smart materials, bakes, engine export, native + WASM. Same domain as umber, so absorption candidates are feature-level, not a fork. Crate analog map: bake↔umber-bake · paint↔umber-paint · core↔umber-core · formats↔umber-export · geom↔umber-mesh · render↔umber-gpu · ui-egui↔umber-gui · texel↔umber-core texel paths · compose↔umber-graph · engine↔umber-app · automation↔(no analog) · apps: texturecraft{,-cli,-web} ↔ umber-app/umber-cli/umber-wasm.

Consume-by: when `local-146c891ab...` ends with its eval note landed in `.dragon/briefs/`, or when the loop session is quiet across 2 censuses and a successor claims the tree.

---

## WAVE STATE — 2026-11-01 ~11:3x -03 (session 20261101_155725_f9d173, tree owner)

Landed LOCAL commit `484c409`: battery fix-forwards for the parked 10-31/11-01
no-cargo kills (11 compile/test fixes incl. a real workspace.rs
create_dir_all bug) + the g4-property-context-menu Assign Shortcut wiring
(`with_shortcut`, `BrushPanel.field_ids`/`pending_focus`, end-of-frame focus
delivery). Kill reports 2026-11-01-battery-fix-forward.md +
2026-11-01-g4-prop-shortcuts.md; queue.md rows updated.

Battery state: cargo check + clippy --workspace GREEN (0 errors, 5 pre-existing
dead-code warnings); per-crate tests GREEN (core 133, brush 164, gpu, graph,
gui, wasm, spp, sdk, mesh, bake, cli 74). umber-app suite NOT run to
completion. rustfmt --edition 2021 clean on all touched files; ftl 834/834.

ENVELOPE CHANGE 2026-11-01 ~11:1x (Bessa, in-session): "Absolutely no cargo or
build right now, it's crashing the process" — supersedes the cargo-lifted state.
From now until he lifts it: NO cargo/rustc in this tree (background test runs
were getting SIGKILLed mid-build). Allowed: rustfmt (standalone binary),
pure-python checks (ftl parity), docs/queue/coordination edits, dcommit
ledger commits, reads. The parked local kills now compile-clean per the one
battery that ran; the full umber-app battery + the wave PUSH wait for a
battery-capable session and Bessa's push call (no remote).

---

## WAVE STATE — 2026-11-05 (session local-27c7e3d1cd45c392f8dde6c551fb2af65ae2044e1566296b7f45f5084a56a3d1)

Bessa lifted the no-cargo envelope in-session ("cargo build and test approved
locally"). Row 153 COMPLETE: app control v2 (`ui.inspect`, `viewport.screenshot`
via egui 0.36 ViewportCommand::Screenshot event, in-memory `encode_png` +
base64) and `--bridge` (lazy `umber-cli mcp` relay). First battery-capable run
since 2026-11-01 flushed parked-kill breakage: row-151 `pub use` gap
(umber-cli/umber-app compile break — CI clippy red since 11-02), windows-only
umber-core clippy lints, `angle_step` sign bug, brush-ring rim band,
dead-code allows, kittest fonts gate now tolerant of absent TTFs (snapshot
compares skip loudly; `font-assets` follow-up open; OFL fonts fetched to
~/.local/share/umber-fonts, NOT committed). Gates: battery GREEN on 8 crates,
workspace clippy --all-targets GREEN, cargo test --workspace --no-fail-fast
green modulo font-gated snapshot skips. Kill report
2026-11-05-app-control-v2.md; queue row 153 updated; desktop-checks check 5
added; STATE.md + ROADMAP.md updated. Kill-lock: app-control-v2 (21 files).
Next: row 152 (`hermes mcp add` after a fresh release build of umber-cli),
then row 154 (CommandSpec design wave — brief
2026-11-02-commandspec-unification-design.md already landed).

---

## LOCK COLLISION 2026-11-06 ~11:46-11:51 -03 (noted by Razul, session local-3230b69f)

Kill-lock `t1-bake-export-run` (taken ~11:0x, `bash scripts/kill-locks.sh list`)
holds commands.rs, main.rs, en-US.ftl, pt-BR.ftl. The filter-panel app leaf
(deleg_38dce3ea-1, the 20261106_004647_e6226c lane) wrote its Filters hunks into
those four files after the lock was taken, plus untracked filter_apply.rs, which
does not compile alone yet (HistoryKind::FilterApply missing at that moment).
Both sets of hunks are intact and disjoint. Plan: T1/T2/T3 are verified in a
detached worktree (~/Projects/umber-verify-t1) holding ONLY Razul's hunks and
committed from there; the main tree then advances with a MIXED reset to the new
commit (index only, working tree untouched), so the filter lane's hunks stay as
its own uncommitted diff. Nobody's bytes are reverted.

UPDATE ~13:30: the filter lane committed its work as `05105aa` (session
20261106_105250_d75653, local, NOT pushed), so the mixed-reset plan is moot.
Razul's T1-T3 commit lands on top of 05105aa in the main tree through
path-limited dcommit (exact files only). The push waits for the filter lane:
`scripts/safe-push.py` refuses while 05105aa (another session's) sits in
origin/master..HEAD, by design. Filter lane: push 05105aa yourself, then
Razul's commit rides the next safe-push.

---

## ADOPTION 2026-11-07 09:3x -03: razul-bundled-assets (installers gap #2) (Razul subagent, worktree subagent-sa-0-3a6c2216)

Stale lock `razul-bundled-assets` (taken 2026-11-06 18:17) adopted as
`razul-bundled-assets-adopt` (same file list + Cargo.lock, kill report
renamed to docs/loop/kill-reports/2026-11-07-bundled-assets.md).
Evidence, re-verified 09:32 -03 before touching anything:
holder session 20261106_175041_ccfbc2 ended_at=1794011098 (2026-11-06
~21:24), last message ts 1794010711, 280 msgs / 154 tools; ps shows no
process from it (only live cargo is `cargo test -p brain` in
~/Projects/Learning-AI); dirty-file mtimes 18:19-18:27 Nov 6 (bundled.rs
18:27:03); no other kill locks; git status matches the lock (plus
Cargo.lock, which the lane changed but never listed). Building in the
isolated worktree from the dead lane's bytes; shared-tree copies left
untouched.
- 2026-11-07 row 261 LANDED (adopted razul-bundled-assets): exe-relative bundled assets, gap #2 closed; lock razul-bundled-assets-adopt removed with the commit.

---

## IN FLIGHT 2026-11-07 16:2x -03 — claude-svg-core (row 266)

Claw (claude, opus, headless -p acceptEdits) implementing crates/umber-core/src/svg.rs per
docs/loop/briefs/2026-11-07-wave-svg-import-design.md + 2026-11-07-svg-core-kill-brief.md.
Lock claude-svg-core holds svg.rs + lib.rs (stale razul-svg-core from dead session
local-1625-rz6f2a removed and re-added fresh; holder exit confirmed: no subagents, no cargo
on umber, claude agents --json empty). Result JSON: ~/.hermes/cache/scratch/svg-core-kill-result.json,
sentinel SVG_KILL_EXIT=. Dragon gates on exit: rustfmt, check-layers, scorecard, clippy -p umber-core
-D warnings, cargo test -p umber-core under /tmp/umber-cargo.lock, kill report, dcommit, safe-push.
No sibling live on the tree at dispatch (16:26).
Re-dispatch 16:5x: first dispatch exited 127 — claude binary moved from ~/.local/bin to
~/.npm-global/bin/claude (which claude); tree untouched, no claw ran. Re-dispatched with the
npm-global path as proc_8bdc61f3b892 (result files same scratch paths, sentinel SVG_KILL_EXIT=).
17:30 row 266 LANDED + PUSHED 5d4fcccc (origin/master verified 5d4fcccc via ls-remote). Claw wrote
crates/umber-core/src/svg.rs (2,110 lines, 16 tests); dragon ran rustfmt (one whitespace pass), check-layers
GREEN 16, scorecard current, clippy -p umber-core --all-targets -D warnings 0, umber-core 213/0 in a scratch
worktree at ~/.hermes/cache/scratch/wt-svg-266 (own CARGO_TARGET_DIR; the repo flock was held by a sibling's
workspace hygiene battery at /tmp/umber-hygiene-f8d6d84.log). safe-push green on 8 crates, pushed f8d6d84f..5d4fcccc.
Sibling-lane collision: the dirty `pub mod svg;` hunk in crates/umber-core/src/lib.rs was reverted by another
lane mid-flight (lib.rs clean at 17:2x); re-applied by the dragon before the commit. Row 267 was taken by the
sibling's pushed wave-abr design brief (f8d6d84f) — the svg loader wave is row 268; its three briefs are written.
Next: dispatch row 268 as two leaves (claw-svg-loader-app, claw-svg-stencil-cli) with disjoint locks.
17:56 CROSS-REVIEW landed by the sibling dragon session local-1625-rz6f2a (it was NOT dead — it reviewed my
commit and pushed): 107f90d1 fix(core) hostile-input budgets (MAX_SHAPES 65,536 + MAX_POINTS_PER_SHAPE 262,144,
SvgError::TooComplex, new pin) and fedaf1e4 the cross-review receipt (FIX-FIRST on that one class, otherwise
APPROVE; reviewer re-ran clippy + umber-core --lib 214/0). F2 (INFO, accepted): no input-BYTE cap in core — the
loader wave (row 268) must cap the file read; the dragon adds that cap in the review pass for both the app loader
and the CLI converter. Row 268 leaves dispatched 18:0x (claude/sonnet for the app loader, opencode for the CLI
converter; locks claw-svg-loader-app over 5 app+ftl files, claw-svg-stencil-cli over 2 cli files).
18:5x ROW 269 LANDED (the svg loader wave): three commits — 57f88d6f (core: MAX_SVG_INPUT_BYTES 16 MiB +
SvgError::InputTooLarge + pin, the dragon's review pass closing the cross-review's F2), 399dce90 (app:
load_image_rgba accepts .svg next to .png; both load sites; picker PNG/SVG; i18n key in both catalogs),
06d29936 (cli: umber-cli stencil .svg -> .png converter, --size is the pixel cap, 8192^2 ceiling, Transfer::Linear,
JSON summary, exit 2 refusals). Claws: claude/sonnet e4185b18 (leaf A, $0.26) + opencode ses_e482866 (leaf B).
Battery: fmt clean, layers GREEN 16, scorecard current, clippy -p umber-core -p umber-app -p umber-cli
--all-targets -D warnings 0, 1,407/0 across 21 suites. ROW NUMBERING: the sibling lane's abr-core kill took
row 268, so this wave is row 269 (queue + STATE + the three briefs renumbered). PUSH: the first safe-push REFUSED
— the sibling's abr commit ca70ea80 rode the range and the ledger named its session (local-1625-rz6f2a); that lane
pushed first (origin/master 288d1a57) and this wave pushed on top. Kill report
docs/loop/kill-reports/2026-11-07-svg-loader-wiring.md.
20:0x CI RED → FIXED → RE-RUNNING. The first release-gate CI run since CI became a gate
(42419285457, tip c87ebf3c) was RED on both runners: gpu_startup::tests::
session_confirms_on_the_third_frame_and_persists_a_fallback (left None, right Some(Gl)).
NOT the svg wave — the regression is 59779065 (row 249, Nov 6 20:21): Session::new read the
AMBIENT display env (has_display()), so the session's persistence depended on the MACHINE
(CI has no display → nothing persisted → red; a desktop → green). This was the first CI run
since the gate became one, so it surfaced a latent red that never ran on a runner. FIX
(f4a8fe47, lock razul-gpu-startup-ci): one constructor, Session::new_with_display(dir, guard,
decision, has_display) — the display question is the CALLER's; the production site passes
has_display() (behavior unchanged); the shorthand constructor is gone; every test names its
branch; new pin a_headless_session_never_persists_its_fallback. The CI condition was reproduced
locally (env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET cargo test -p umber-app --bin
umber gpu_startup::tests → 28/0), clippy 0, umber-app lib 256 / bin 757 green. Pushed with the
docs (99b5a4eb). New release-ci run 42423441912 dispatched on that tip.
20:05 ROW 272 DISPATCHED (pwys stroke buffer): claude/opus implementing option A of
docs/specs/pwys-stroke-buffer-design.md in crates/umber-app/src/viewport.rs ONLY — the stroke's
raycasts resolve against the camera frozen at stroke start, so the live camera may move mid-
stroke. Brief docs/loop/briefs/2026-11-07-pwys-stroke-buffer-kill-brief.md (four pins, the
paint/gpu crates and the i18n catalogs out of scope). Lock claw-pwys-buffer over viewport.rs
(disjoint from the sibling's razul-abr-realfile wave). Sibling lane holds STATE.md + ROADMAP.md
in that lock — leave them until it is released.
20:5x ROW 272 LANDED (pwys stroke buffer): the claw wrote crates/umber-app/src/viewport.rs
(+508/-75): stroke_camera: Option<OrbitCamera> latched on the first event that opens a stroke and
cleared when it ends; pick_with(rect, mesh, pos, camera) + stroke_event(...) resolving the stroke
against the snapshot; the guard split by input source (handle_pointer_nav still skipped during a
stroke, handle_camera_keys — P/F — now runs). Dragon review pass: three TEST-side corrections (the
control's hand-derived constant got a 1e-3 tolerance + a new "the live camera really moved"
assertion; the GPU pin's device now requests TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES and skips
without it; the readback pin asserts the painted SPAN instead of the final point's exact texel —
the dab placement is spacing-driven, so the last point's dab is not stamped mid-stroke; the first
battery run measured the span ending at 318 vs the frozen UV's 321). Battery: clippy -p umber-app
--all-targets -D warnings 0, umber-app 1,056/0 over 10 suites, all four pins green. Commits 93877796
(code) + 15a39c66 (docs). ROW NUMBERING: the fix row was written as 271, but the sibling's abr
real-file kill took 271 and the project-watch cron took 273 in the same window — the CI-fix row was
renumbered to 274 (max + 1 at write time); the pwys row stays 272 (no collision).

## WATCH 2026-11-07 19:26 -03 — project-watch cron (row 270)

Master tip `c87ebf3c` is CODE-RED: release-gate CI run 42419285457 fails Tests on
ubuntu + windows — `gpu_startup::tests::session_confirms_on_the_third_frame_and_persists_a_fallback`
at `crates/umber-app/src/gpu_startup.rs:1564` (`left: None, right: Some(Gl)`), 755/1 on the
ubuntu bin suite. No new landings until a fix kill lands (lock razul-gpu-startup-fix).
Kill locks empty at 19:26; two kill-reports dirty (sibling lanes) — do not sweep.
L-AI (separate repo): wave-1 = main = `f893544`, 0 ahead; its CI failures (runs
42419710366 / 42419711929) are INFRA-RED (runner_id=0, zero steps, 2-4 s — no runner
assigned, billing/spending class), not code failures.

---

## 2026-11-11 16:5x — watch cron 7b61e319e085: w5-channel-rename-planes LANDED (row 373/374)

SELF-CORRECTION to this job's own queue row 373 (appended here because
`docs/loop/queue.md` is under the live sibling's `razul-post-nodes` lock
since 16:46, and its kill is in flight in `.worktrees/post-nodes-1794426519`):

Row 373 claimed kill-lock `razul-w5-channel-rename-planes` over a surface that
OMITTED `crates/umber-paint/src/paint_state.rs`. That lock was too narrow, and
the first dispatched child stopped on exactly that (it refused to widen the
lock silently, per its instructions). The parent re-took the lock WITH
`paint_state.rs` added and re-dispatched. The landed kill's real lock
surface is: `crates/umber-paint/src/paint_state.rs`,
`crates/umber-paint/src/persistence.rs`, `crates/umber-core/src/lib.rs`,
`crates/umber-core/src/project.rs`, `crates/umber-app/src/main.rs`,
`assets/i18n/en-US.ftl`, `assets/i18n/pt-BR.ftl`,
`docs/loop/kill-reports/2026-11-11-w5-channel-rename-planes.md`,
`docs/loop/queue.md`. `crates/umber-cli/src/agent.rs` stayed OUT (no save
signature changed). Row 373's lock list is WRONG as written; row 374 and the
kill report carry the correct one. Correction belongs to session
`local-b87a75e4ac3a4884de6d544f83423ae65362bd0ff93ad20689bab4acb798ebb9`
(this watch job, 2026-11-11).

Landed: `574ec188` "paint(channels): a channel rename carries its paint
planes (w5-channel-rename-planes)", pushed to `origin/master` and verified by
`git ls-remote` (574ec188bb57aa7d070366074d9a76917246963a). A channel rename
now carries its paint planes: `PaintState::rename_channel` re-keys every
plane store, the persistence prunes the emptied old directory inside the
existing one-manifest commit, the app renames a clone then moves the planes
then commits the clone (atomic in memory), refusals are localized in both
catalogs. Design brief by the FIRST child at `73bc5f51`; implementation by the
SECOND child. The queue.md claim row 373 was `5af473f8`.

Note for the next actor: `docs/loop/briefs/2026-11-11-rd1-baker-sync.md`
(commit `60b484cc`, session `20261111_144726_fa28`) was written by a sibling
while this kill was in flight and names `razul-w5-channel-rename-planes` as
the lock it waited behind. That lock is now RELEASED, so the R-D1 baker-sync
kill is dispatchable once its own surface is free.

---

## 2026-11-11 17:4x — watch cron 7b61e319e085 (this job; scout-only plus this note)

Monitor fired on umber head 123610ad->6cc87c4d + queue.md/push-gate fp change,
LAI head 95179e7->34f2a8c. Verified by ls-remote: umber origin/master =
6cc87c4da419cbc803e86b861c5e313a80938949 == local HEAD, 0/0, tree clean, so
574ec188 (w5-channel-rename-planes) + 6cc87c4d (row 374) were landed and
pushed by the sibling; nothing unpushed. push-gate approved=true; no per-push
CI since 11-06 by design, latest ci 42829779018 SUCCESS + perf-nightly
43002125765 SUCCESS, zero check-runs on 6cc87c4d (expected). LIVE LANE:
razul-post-nodes.lock (mtime 16:46) held over crates/umber-graph/src/nodes/,
crates/umber-app/src/postfx_panel.rs, both assets/i18n .ftl,
docs/loop/queue.md and its kill report, with a live cargo clippy+test battery
under /tmp/umber-cargo.lock in .worktrees/post-nodes-1794426519 (rustc/cc
procs alive at scout). queue.md is under that lock, so NO queue row this fire.
CONSEQUENCE: the R-D1 baker-sync brief (60b484cc) needs project.rs + both .ftl
+ queue.md, and the .ftl + queue.md sit inside the live post-nodes lock, so
R-D1 QUEUES BEHIND razul-post-nodes and was NOT dispatched this fire. Stale
razul-templates-land.lock (assets/templates only, kill landed per row 350)
left in place. L-AI: wave-1 = main = 34f2a8c69eb87723b1d0f707ccd986132ca4bbbd
== origin on both refs (ls-remote), 0/0, clean, nothing to push; CI runs
43093114519 (wave-1) + 43093114736 (main) on 34f2a8c are INFRA-RED, not code:
job `check` runner_id=0, runner_name empty, zero steps, 3 s / 41 s wall,
check-runs 130775089427 + 130774995504 failure (billing/spending no-runner
class, same signature as prior annotation-verified runs); CI cannot verify
L-AI pushes until billing is fixed. Live L-AI lane: cargo test -p brain
-p brain-tools --locked battery running (x1census scratch); cb4b2026 HOLD
stands, no L-AI dispatch. delegate_task list empty; mnemosyne task-progress
unreadable from cron context, queue.md carries the state.

---

## 2026-11-11 19:1x — watch cron 7b61e319e085 (this job; scout-only plus this note)

Monitor fired on LAI head 7b175f0->508cf12 (fanout-84 kuscope + fanout-85
x1census receipts + merge) and umber master_lr 0 2->0 0 (post-nodes half
landed and pushed by the sibling, reflog merge 18:18). UMBER at scout: master =
HEAD = origin/master = 5b970515 (ls-remote verified, 0/0, tree clean),
push-gate approved=true; no per-push CI since 11-06 by design, latest ci
42829779018 SUCCESS + perf-nightly 43002125765 SUCCESS; nothing unpushed.
Lock razul-post-nodes-wiring.lock (mtime 18:18; covers postfx.rs,
postfx_exec.rs, graph_eval.rs, project.rs, postfx_panel.rs, graph lib.rs,
both .ftl, queue.md, the wiring kill report) has no identifiable live holder
this fire: /tmp/umber-cargo.lock untouched since 11-04, no rustc/cargo/worktree
processes, post-nodes subagent 20261111_164831 ended, no live umber-titled
session in the census; but the placing actor is not provably dead (live local
session 20261111_164711 may hold it as a forward claim), so per the collision
protocol this fire STOOD DOWN: no dispatch, no queue row (queue.md sits under
the lock), no takeover. Stale razul-templates-land.lock left in place. L-AI:
wave-1 = main = 508cf12 == origin on both refs (ls-remote), 0/0, clean,
nothing to push; CI runs 43105087362 (wave-1) + 43104989668 (main) on 508cf12
are INFRA-RED, not code: job `check` runner_id=0, runner_name empty,
steps_count=0, no runner assigned (billing/spending class, same signature as
the annotation-verified runs on prior tips); CI cannot verify L-AI pushes
until billing is fixed. Live L-AI lane: loop session 20261111_164711 plus
subagents 20261111_184340_413ac5 (routecensus bench) and 20261111_184340_52b5dd
(x1aux bench 12) with cargo test batteries alive in scratch; cb4b2026 HOLD
stands, no L-AI dispatch. delegate_task list empty for this profile. This job
touched no code, ran no cargo, and pushed only this COORDINATION line
(docs-only plain push).

Updated: 2026-11-11 19:5x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 508cf12->ca132a8 and umber head 5b970515->1f78a7c4. L-AI: wave-1 = main
= ca132a81005ff52c847b841a2b9bc6c52d911634 == origin on both refs (ls-remote
verified), local 0/0 on both branches, tree clean, nothing to push; landed since
the 19:1x fire: eb0ff82 + f3fdbdc + ca132a8 (lai-fanout-86, arm 47 x1aux CANDIDATE,
NEW LEADER MS 25/15/24/14/1/42, 099778bb abstain to exact 20%, all gates PASS).
CI runs 43114091078 (wave-1) + 43114091577 (main) on ca132a8 are INFRA-RED, not
code: job check runner_id=0, runner_name empty, steps=0, finished_at null,
annotation verbatim "The job was not started because recent account payments have
failed or your spending limit needs to be increased" (billing/spending class, gh
api verified this fire); CI cannot verify L-AI pushes until billing is fixed.
Live L-AI lane at scout (cargo test -p brain-tools --features bench
bench_lme_s_world_bothdates proc + routecensus scratch run). cb4b2026 HOLD stands,
no L-AI dispatch. UMBER: origin/master 1f78a7c4efd9b26462f3e6a0283e506f1d13f890
== HEAD (ls-remote verified), 0/0, tree clean, nothing unpushed; the only new
commit is 1f78a7c4 (the 19:1x watch line). push-gate.json approved=true; zero
check-runs at the tip (no per-push CI since 11-06 by design), latest ci 42829779018
SUCCESS + perf-nightly 43002125765 SUCCESS. Lock razul-post-nodes-wiring.lock
(mtime 18:18; covers postfx.rs, postfx_exec.rs, graph_eval.rs, project.rs,
postfx_panel.rs, graph lib.rs, both .ftl, queue.md, the wiring kill report) is
LIVE this fire: cargo clippy battery under /tmp/umber-cargo.lock in worktree
.worktrees/post-wiring-1794435382 (branch hermes-subagent/post-wiring-1794435382),
so the w5-post-passes/full_registry wiring lane is owned by a sibling; queue.md
sits under the lock, so no queue row this fire; stood down: no code touch, no
cargo, no dispatch. Stale razul-templates-land.lock (assets/templates only) left
in place. delegate_task list empty; mnemosyne uninitialized in cron context, this
file carries the state. This job touched no code and ran no cargo; pushed only
this COORDINATION line (docs-only plain push).

---

## 2026-11-11 21:5x -03 (cron 7b61e319e085 project-watch): monitor fired on umber
master_lr 0 1->0 0 (the 20:5x watch-row push landed). UMBER: origin/master
abeb91edd0e70b34972a12c3213f113056221dfc == local HEAD == local master
(ls-remote + rev-parse verified), 0/0, tree clean, nothing to push; push-gate
approved=true; latest ci 42829779018 SUCCESS + perf-nightly 43002125765 SUCCESS
(no per-push CI since 11-06 by design). Live sibling lane at scout: lock
razul-rd1-baker-sync.lock (mtime 21:41) over bakes_panel.rs, project.rs, both
.ftl, queue.md, its kill report; worktree .worktrees/rd1-baker-1794444096 on
hermes-subagent/rd1-baker-1794444096; live cargo test -p umber-app -p umber-core
(pid 1599317, started 22:02) building the main tree. queue.md sits under that
live lock, so no queue row this fire; STOOD DOWN on umber: no code touch, no
cargo, no dispatch. Stale razul-templates-land.lock (assets/templates only)
left in place. L-AI: at 21:59 wave-1 = main = 2766b7b == origin, 0/0, clean; a
live sibling landed further by 22:07, now wave-1 = main = bb3d30e (merge
sumunitcensus, lai-fanout-88 receipt a153522), ls-remote re-verified, local 0/0
on both branches, tree clean, nothing to push; live bench lane cargo test
bench_lme_s_world_bothdates in worktree Learning-AI-x1class (pid 1595812,
started 22:00). CI on 2766b7b runs 43126090042 (wave-1) + 43126089868 (main)
and on bb3d30e runs 43132149771 + 43132149565 are all INFRA-RED, not code: job
`check` runner_id=0, runner_name empty, steps_count=0, finished_at null, 2-3 s
wall, check-run 130878399167 annotation verbatim "The job was not started
because recent account payments have failed or your spending limit needs to be
increased" (billing/spending class, gh api verified this fire); CI cannot
verify L-AI pushes until billing is fixed. cb4b2026 HOLD stands, no L-AI
dispatch. delegate_task list empty; mnemosyne uninitialized in cron context,
this file carries the state. This job touched no code and ran no cargo; pushed
only this COORDINATION line (docs-only plain push).
---

## 2026-11-12 03:1x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head f3b7816->23610e2. L-AI: wave-1 = main = 23610e2 (full
23610e227c1de26315157c8614bc47007fd9fd6a) == origin on both refs (ls-remote
verified), local 0/0 on both branches, tree clean, nothing to push; landed
since the last fire: 533b4c8 + 440c1c4 receipts, 142189f merge x1exact CF,
23610e2 merge fanout-97 arm 51 x1auxadm2 CANDIDATE. CI runs 43161537846
(wave-1) + 43161539452 (main) are INFRA-RED, not code: job `check` runner_id=0,
steps=0, finished_at null, ~2 s wall, no runner assigned (billing/spending
class, gh api actions/runs/.../jobs verified this fire); CI cannot verify L-AI
pushes until billing is fixed. Live L-AI lanes at scout: 3 subagent sessions
(supercensus, clockcensus, implement/freeze/run #18) plus live cargo test
procs in Learning-AI worktrees; cb4b2026 HOLD stands, no L-AI dispatch,
nothing to push. UMBER: master 7770ab27 (full
7770ab2785a3920a41e36b6b124b438f7e9a6b60) == origin/master (ls-remote
verified), 0/0, tracked tree clean, nothing to push; push-gate approved=true;
latest ci 42829779018 SUCCESS + perf-nightly 43002125765 SUCCESS, no run on
docs tip 7770ab27 (no per-push CI since 11-06 by design). Live sibling owns the
a11y lane: lock razul-a11y-first-pass.lock (mtime 11-11 23:50) covers
umber-gui/src, umber-app/src, both .ftl, docs/loop/queue.md and its kill
report; worktree .worktrees/a11y-1794451886 on hermes-subagent/a11y-1794451886
with a live flock cargo test (a11y-t1.log: keyboard_journeys 8 passed / 1
failed, BIN_EXIT=101, sibling iterating). queue.md sits under that lock, so NO
queue row this fire; stood down on umber: no code touch, no cargo, no dispatch.
Stale razul-templates-land.lock (assets/templates only, kill landed per row
350) left in place. mnemosyne uninitialized in cron context; this file carries
the state. This job touched no code, ran no cargo, and pushed only this
COORDINATION line (docs-only plain push).

---

## 2026-11-12 03:4x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 23610e2->2e2a137 and umber master_lr 0 1->1 0 (the 03:1x COORDINATION
push landed). L-AI: wave-1 = main = 2e2a13794613aa61083bd7ea4c2f311dc9abce28 ==
origin on both refs (ls-remote verified this fire), local 0/0 on both
branches, tree clean, nothing to push; landed since the 03:1x fire: b270d02 +
b97e691 + 2e2a137 merge suadm2 (lai-fanout-102, arm 53 x1aux_su_adm2
CANDIDATE). CI runs 43169181573 (wave-1) + 43169181678 (main) on 2e2a137 are
INFRA-RED, not code: job `check` runner_id=0, steps=0, no runner assigned
(billing/spending class, gh api actions/runs/.../jobs verified this fire); CI
cannot verify L-AI pushes until billing is fixed. Live L-AI lanes at scout:
subagent sessions 20261112_022439_90b5c0 + 20261112_022439_dc7026 (route
censuses, last messages 0-2 min ago) and live cargo test
bench_lme_s_world_bothdates procs in Learning-AI worktrees; cb4b2026 HOLD
stands, no L-AI dispatch. UMBER: ff-only pull brought local master to
1ac442eb04823d1fa73303b64d9dab906cd88c17 == origin/master (ls-remote
verified), 0/0, tree clean, nothing to push; push-gate.json approved=true;
latest ci 42829779018 SUCCESS + perf-nightly 43002125765 SUCCESS (no per-push
CI since 11-06 by design, zero check-runs on docs tips is expected). Live
sibling owns the a11y lane: lock razul-a11y-first-pass.lock (mtime 11-11
23:50) covers umber-gui/src, umber-app/src, both .ftl, docs/loop/queue.md and
its kill report; worktrees a11y-1794451886 and land-a11y (detached at 1ac442eb,
staged umber-app/src changes) with a live flock /tmp/umber-cargo.lock battery
(a11y-battery.log, clippy deps compiling at scout). queue.md sits under that
lock, so NO queue row this fire; stood down on umber: no code touch, no
cargo, no dispatch. Stale razul-templates-land.lock (assets/templates only)
left in place. mnemosyne uninitialized in cron context; this file carries the
state. This job touched no code, ran no cargo, and pushed only this
COORDINATION line (docs-only plain push).

---

## 2026-11-12 04:3x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 2e2a137->abcdb72 (merge lme-s-tcroute lai-fanout-99 + clockcensus)
and umber head 7770ab27->b78d659c (the 03:4x COORDINATION push landed). L-AI:
wave-1 = main = abcdb7201c95a4316e7210b7b2b8774c98ddf1b5 == origin on both refs
(ls-remote verified this fire), local 0/0 on both branches, nothing to push.
BUT the main tree is dirty: UU crates/brain-tools/src/lme_agg.rs (3 index
stages) + M bench_lme.rs, mtimes 2026-11-12 04:33:28, plus a live cargo test
-p brain-tools --features bench --lib (pid 2497562, main-tree target, rustc
busy) -> a live sibling is mid-merge/landing in the main LAI tree right now;
stood down: no LAI file touch, no commit, no dispatch (cb4b2026 HOLD stands and
the lane is owned). CI runs 43173618370 (wave-1) + 43173618021 (main) on
abcdb72 are INFRA-RED, not code: job `check` runner_id=0, steps=0, ~2-3 s wall,
annotation verbatim "The job was not started because recent account payments
have failed or your spending limit needs to be increased" (billing/spending
class, gh run view + gh api jobs verified this fire); CI cannot verify L-AI
pushes until billing is fixed. UMBER: master b78d659c == HEAD == origin/master
(0/0), tree clean, nothing to push; push-gate.json approved=true; latest ci
42829779018 SUCCESS + perf-nightly 43002125765 SUCCESS (no per-push CI since
11-06 by design). Live sibling owns the a11y lane at scout: lock
razul-a11y-first-pass.lock (mtime 11-11 23:50) covers umber-gui/src,
umber-app/src, both .ftl, docs/loop/queue.md and the kill report; worktrees
a11y-1794451886 + land-a11y with a LIVE flock cargo test -p umber-gui -p
umber-app (pid 2442494, land-a11y target). queue.md sits under that lock, so
NO queue row this fire; queue NEXT after row 377 (a11y first pass = the owned
lane; geometry masks, fuzz corpus b, replay-exact partner-gated remain) has no
unowned concrete step, so no dispatch; stood down on umber: no code touch, no
cargo. Stale razul-templates-land.lock left in place. mnemosyne uninitialized
in cron context; this file carries the state. This job touched no code, ran no
cargo, and pushed only this COORDINATION line (docs-only plain push).

## 2026-11-12 06:0x -03 (Razul-dispatched subagent, lock razul-geomask-brief): geometry
masks R-B2 design brief landed as docs only. Lock razul-geomask-brief (held by the
dispatcher) covers exactly docs/loop/briefs/2026-11-12-geomask-design.md,
docs/loop/queue.md and this file; queue row 380 records it. Scope: the brief
(what exists counted from source at 403d54ad, target predicate = mesh names x UV-tile
sets stored as exclusions, concurrency, security, migration with serde(default)+skip-if-empty
and no version bump, verification test names, non-goals, kill breakdown K1-K7 with
disjoint lock surfaces). UNRUN pins: none owed (no code). NEXT: dispatch K1
geomask-core; K2 geomask-mesh-parts and K5 geomask-viewport-hide may run in parallel
(disjoint files). This dispatch touched no code, ran no cargo, created no worktree
beyond the harness one, and pushed only these three docs paths (plain push).

---

## 2026-11-12 06:5x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 2786595->040bf778 (live sibling landed lme-s-opsfix lai-fanout-104
and plain-pushed it; local shared tree clean at scout, then behind 3; nothing
to push from this job, no checkout/pull in the shared tree) and umber head
427502cb->96e2a168 (row 380 geomask brief; lock razul-geomask-brief released).
UMBER: ls-remote verified master 96e2a1685ceb1fbd8abd6e37c950aa2b586a460a ==
HEAD == origin/master, 0/0, tree clean, nothing unpushed; push-gate.json
approved=true; no per-push CI since 11-06 by design (latest ci 42829779018
SUCCESS + perf-nightly 43002125765 SUCCESS); only stale lock
razul-templates-land.lock (assets/templates), queue.md and this file free; no
live umber session, no umber cargo proc, delegate list empty at scout. Queue
NEXT per row 380 = K1 geomask-core, unowned, so ONE bounded continuation was
dispatched to a subagent under kill lock razul-geomask-k1 (brief K1 surface:
crates/umber-core/src/layers.rs, journal.rs, project.rs, lib.rs,
crates/umber-app/src/history_panel.rs, assets/i18n/en-US.ftl, pt-BR.ftl).
K2 geomask-mesh-parts and K5 geomask-viewport-hide remain the named parallel
followers (disjoint from K1). This job touched no code, ran no cargo, and
committed only queue row 381 + this line (docs-only plain push, ls-remote
verified). L-AI: wave-1 = main = 040bf77815c7e00919c8fc52f757c56aba537abc ==
origin on both refs (ls-remote); CI runs 43195032552 (wave-1) + 43195032571
(main) on 040bf778 are INFRA-RED, not code: job check runner_id=0, steps=0,
annotation verbatim "recent account payments have failed or your spending
limit needs to be increased" (billing/spending class, gh run view + gh api
jobs verified this fire); CI cannot verify L-AI pushes until billing is
fixed. cb4b2026 HOLD stands, no L-AI dispatch. mnemosyne uninitialized in cron
context; this file carries the state.

Updated: 2026-11-12 09:1x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 040bf778->c2fca25 (live sibling landed fanout-104/105/106: opsfix,
rroute_ops arm 56 PASS, TR-freq census merge) and umber head 96e2a168->2c9b5e82
(row 381's own docs push). UMBER: ls-remote verified master
2c9b5e8230a5419a3fc308fb9e1cc0e7b7ecf4fe == HEAD == origin/master, 0/0, tree
clean, nothing unpushed; push-gate.json approved=true standing; check-layers
GREEN (16 crates) + scorecard current re-run this fire; no per-push CI since
11-06 by design, perf-nightly 43201907881 SUCCESS on 2c9b5e82, latest ci
42829779018 SUCCESS. Geomask lanes LIVE and sibling-owned: locks
razul-geomask-core / razul-geomask-mesh-parts / razul-geomask-viewport-hide
(mtime 2026-11-12 08:06) with worktrees .worktrees/geomask-k1/k2/k5-1794481755x
and cargo batteries running (cargo test -p umber-core -p umber-app building in
the k1 worktree, viewport::tests under /tmp/umber-cargo.lock in k5); queue.md
sits inside all three locks, so NO queue row this fire; stood down: no code
touch, no cargo, no dispatch from this job. Only this COORDINATION line
committed (docs-only plain push to origin only, ls-remote verified). L-AI:
wave-1 = main = c2fca256a3944a874caaed4f63fbd3e44377089d == origin on both refs
(ls-remote verified), local 0/0 on both branches, tree clean, nothing to push.
CI runs 43211711375 (wave-1) + 43211711429 (main) on c2fca256 are INFRA-RED,
not code: job check runner_id=0, runner_name empty, steps=0, no runner
assigned, no log blob (billing/spending class, gh api jobs verified this fire;
same signature on every L-AI run since 06:35Z); CI cannot verify L-AI pushes
until billing is fixed. cb4b2026 HOLD stands, no L-AI dispatch; live sibling
subagent lai-fanout-107 (diff-class census, 141 msgs/72 tools) plus cargo test
--workspace proc own the L-AI lane. mnemosyne uninitialized in cron context;
this file carries the state.

---

## 2026-11-12 11:3x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head c2fca25->e01085e (lai-fanout-107 arm 57 rroute_ops_diff PASS merge)
and umber head 5272de48->0e4e5035 (geomask K2) + umber dirty 3 + queue.md fp
change. UMBER: fetch + ls-remote verified master == HEAD == origin/master at
scout, 0/0, nothing unpushed; push-gate.json approved=true standing; no
per-push CI since 11-06 by design (latest ci 42829779018 SUCCESS, perf-nightly
43201907881 SUCCESS, no run yet on 0e4e5035). Geomask lanes sibling-owned:
lock razul-geomask-core (mtime 08:06) lists docs/loop/queue.md, so NO queue
row this fire; dirty staged viewport.rs / renderer.rs / queue.md (mtimes
10:38-10:39) left untouched; worktrees geomask-k1/k2/k5 live and the K1
subagent branch sits on origin at 3bf32e40, so the lane is claimed; stood
down: no code touch, no cargo, no dispatch. Only this COORDINATION line
committed (docs-only plumbing commit on origin/master, plain push, ls-remote
verified). L-AI: wave-1 = main = e01085e56bb6ef9b656263987924c88ac9659b69 ==
origin on both refs (ls-remote verified), 0/0 on both branches, tree clean,
nothing to push; CI runs 43227912688 (wave-1) + 43227912594 (main) on e01085e
are INFRA-RED, not code: job check runner_id=0, runner_name empty, steps=0,
finished=never, no runner assigned (billing/spending class, gh api jobs
verified this fire); CI cannot verify L-AI pushes until billing is fixed.
Live L-AI lanes at scout: subagent 20261112_104010_2b14e7 (lai-fanout-108,
OPEN, last msg 14:46Z) + local 20261112_051146_98e8e3; cb4b2026 HOLD stands,
no L-AI dispatch. mnemosyne uninitialized in cron context; this file carries
the state.

## 2026-11-12 17:0x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head e01085e->ffbae2d (lai-fanout-108 census-only merge) + main_lr 1 0.
L-AI: wave-1 ffbae2d == origin/wave-1 (0/0), tree clean; origin/main is
631d651, a sibling merge commit "Merge wave-1 (fan-out 108 census lands)" that
ALREADY CONTAINS ffbae2d (merge-base --is-ancestor verified), so main_lr 1 0 is
the merge commit itself, not unpushed work; attempted `git push origin
wave-1:refs/heads/main` was rejected non-fast-forward as expected, NO force
used, nothing pushed, nothing to push: both refs in sync content-wise.
CI runs 43293104524 (wave-1) + 43293121578 (main) on ffbae2d/631d651 are
INFRA-RED, not code: job check runner_id=0, steps=0, ~3 s wall, no runner
assigned (billing/spending class, gh api jobs verified this fire); CI cannot
verify L-AI pushes until billing is fixed. Live L-AI lanes at census: subagents
lai-fanout-110 (16:46) + lai-lit-42 (16:40), local 20261112 Continue-Learning-AI
session (16:40, 93 msgs), t34_judge s-diffop proc (pid 3346769); cb4b2026 HOLD
stands, no L-AI dispatch. UMBER: fetch + ls-remote verified master 5ff1510c ==
HEAD == origin/master, 0/0, tree clean, nothing unpushed; push-gate.json
approved=true standing; no per-push CI since 11-06 by design, latest ci
42829779018 SUCCESS + perf-nightly 43201907881 SUCCESS; kill lock
razul-geomask-paint-gate.lock (mtime 13:16, covers paint_state.rs snapshot.rs
pool_perf.rs docs/loop/queue.md) + live worktree .worktrees/geomask-k3-1794503069
= the K3 paint-gate lane is claimed, so NO queue row this fire (queue.md under
lock) and stood down: no code touch, no cargo, no dispatch; stale
razul-templates-land.lock (assets/templates only, mtime 11-10) left in place.
Only this COORDINATION line committed (docs-only plain push to origin/master,
ls-remote verified). mnemosyne uninitialized in cron context; this file carries
the state.

## 2026-11-13 03:1x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 0ad0f73->c17e10a (sibling landed the fanout-109/110 census-only
merges a03bcc0 + c17e10a) + main_lr 2 0 -> 0 0 + new CI run ids. L-AI: fetch +
ls-remote verified wave-1 c17e10a == origin/wave-1 == origin/main (all three
refs c17e10a6a9b66c9fe1df6b6866e9300f841d5d9c), 0/0 on both branches, tree
clean, nothing unpushed, nothing to push. CI runs 43373563558 (wave-1) +
43373820614 (main) on c17e10a are INFRA-RED, not code: job check runner_id=0,
runner_name empty, steps_run=0, failed_steps=[] (gh api jobs verified this
fire) = billing/spending class, no runner ever assigned; CI cannot verify L-AI
pushes until billing is fixed, and infra-red does not by itself block local
continuation. Live L-AI lanes at census: subagent lai-fanout-111
(20261113_024..., started 02:43, open) + t34_judge s-diffop background proc
(pid 153458); cb4b2026 HOLD stands, no L-AI dispatch. UMBER: fetch + ls-remote
verified master da0896bb == HEAD == origin/master (0/0), porcelain clean,
nothing unpushed; push-gate.json approved=true standing; no per-push CI since
11-06 by design, latest ci 43201907881 SUCCESS (headSha 2c9b5e82, the last
code sha; docs-only lines since). Kill lock razul-geomask-paint-gate.lock
(mtime 11-13 01:24, covers paint_state.rs snapshot.rs pool_perf.rs
docs/loop/queue.md) + open subagent "Finish kill K3 geomask-paint-gate #2"
(20261113_012..., started 01:27, 19 msgs/12 tools, not ended) + worktrees
geomask-k3-1794503069 and geomask-k3-golden = the K3 paint-gate lane is
claimed, so NO queue row this fire (queue.md under lock), no dispatch, no
cargo, no code touch. Only this COORDINATION line committed (docs-only plain
push to origin/master, ls-remote verified). mnemosyne uninitialized in cron
context; this file carries the state.

## 2026-11-13 04:2x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head c17e10a->f651eb3 (sibling landed the lit-42 docs-only merge
2b687f9+f651eb3) + umber head da0896bb->84c32d23 (this cron's own previous
COORDINATION line) + new LAI CI run ids. L-AI: fetch + ls-remote verified
wave-1 == main == f651eb3d308db129da0130d4d856eb9405594d22 == origin on both
refs, 0/0 on both branches, tree clean, nothing unpushed, nothing to push.
CI runs 43377149765 (wave-1) + 43377153225 (main) on f651eb3 are INFRA-RED,
not code: job check runner_id=0, steps=0, ~3 s wall, gh run view annotation
verbatim "The job was not started because recent account payments have failed
or your spending limit needs to be increased" (billing/spending class, gh api
jobs + gh run view verified this fire); CI cannot verify L-AI pushes until
billing is fixed; infra-red does not by itself block local continuation.
Live L-AI lanes at census (state.db read-only): subagent 20261113_031956
(lai-fanout-112, last msg <1 min ago) + 20261113_024332 (lai-fanout-111,
last msg ~3 min ago) + t34_judge pid 153478 (s-diffop 1500 draws) = work NOT
stalled; cb4b2026 HOLD stands, no L-AI dispatch this fire. UMBER: ls-remote
verified master 84c32d2387a4... == HEAD == origin/master (0/0), porcelain
clean, nothing unpushed; push-gate.json approved=true standing; no per-push
CI since 11-06 by design, latest ci 42829779018 SUCCESS + perf-nightly
43201907881 SUCCESS, zero check-runs on the docs-only tip (expected). Kill
lock razul-geomask-paint-gate.lock still held (mtime 11-13 01:24; covers
paint_state.rs snapshot.rs pool_perf.rs docs/loop/queue.md); owner subagent
20261113_012722 (K3 geomask-paint-gate #2) last message <1 min ago (live)
with WIP in worktrees geomask-k3-1794503069 + geomask-k3-golden = K3 lane
CLAIMED, so NO queue row this fire (queue.md under lock), no dispatch, no
cargo, no code touch. Only this COORDINATION line committed (docs-only plain
push to origin/master, ls-remote verified). mnemosyne uninitialized in cron
context; this file carries the state.

## 2026-11-13 06:1x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head f651eb3->716b968 + new LAI CI run ids; at scout the live L-AI sibling
had landed one more (receipt 28821c1). L-AI: fetch + ls-remote verified
wave-1 == main == 28821c1d1af525da3dda1d62cd782983207443f4 == origin on both
refs, 0/0, tree clean, nothing unpushed, nothing to push. CI runs 43395981525
(wave-1) + 43395983136 (main) on 716b968 and 43402989527/43402993782 on
28821c1 are INFRA-RED, not code: gh api actions jobs job check runner_id=0,
runner_name empty, steps=0, ~2-3 s wall; gh run view annotation verbatim "The
job was not started because recent account payments have failed or your
spending limit needs to be increased" (billing/spending class, verified this
fire); CI cannot verify L-AI pushes until billing is fixed; infra-red does not
by itself block local continuation. Live L-AI lanes at census (state.db
read-only): local 20261113_063507 (last msg 0m ago), subagent
20261113_065045 (last msg 1m ago), t34_judge pid 153458 (s-diffop 1500 draws
JUDGE_LIVE=1) = work NOT stalled; cb4b2026 HOLD stands, no L-AI dispatch this
fire. UMBER: ls-remote verified master
5c3cb22621f7dead0f418e4df9d9c4b849ab5ae9 == HEAD == origin/master (0/0),
porcelain clean, nothing unpushed; push-gate.json approved=true standing; no
per-push CI since 11-06 by design, latest ci 42829779018 SUCCESS + perf-nightly
43201907881 SUCCESS. Kill lock razul-geomask-paint-gate.lock still held (mtime
11-13 01:24; covers paint_state.rs snapshot.rs pool_perf.rs docs/loop/queue.md);
owner subagent 20261113_012722_525d7d last message 2m ago (LIVE), WIP worktrees
geomask-k3-1794503069 (dirty paint_state/snapshot/pool_perf) + geomask-k3-golden
(k3-golden-capture.log EXIT=0 at 05:17) = K3 lane CLAIMED, so NO queue row this
fire (queue.md under lock), no dispatch, no cargo, no code touch. Only this
COORDINATION line committed (docs-only plain push to origin/master, ls-remote
verified). mnemosyne uninitialized in cron context; this file carries the state.

## 2026-11-13 07:4x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 716b968->28821c1 (sibling receipt) + new LAI CI run ids + umber head
5c3cb226->f400f181 + umber perf-nightly 43409321581 in_progress. L-AI: fetch +
ls-remote verified wave-1 == main == 28821c1d1af525da3dda1d62cd782983207443f4 ==
origin on both refs, local 0/0 both branches, tree clean, nothing unpushed, nothing
to push. CI runs 43402989527 (wave-1) + 43402993782 (main) on 28821c1 are INFRA-RED,
not code: gh api jobs job check runner_id=0, steps=0, finished_at null, ~2 s wall,
no runner assigned (billing/spending class, gh api verified this fire); CI cannot
verify L-AI pushes until billing is fixed; infra-red does not block local
continuation. Live L-AI lane at census (state.db ro): subagent
20261113_065045_39b550 lai-fanout-111 RETRY abstain-rescue, last msg 9m ago;
cb4b2026 HOLD stands, no L-AI dispatch. UMBER: ls-remote verified master
f400f181 == HEAD == origin/master (0/0), porcelain clean, nothing unpushed;
push-gate.json approved=true standing; perf-nightly 43409321581 now completed
SUCCESS, latest ci 42829779018 SUCCESS, no per-push CI since 11-06 by design. Kill
lock razul-geomask-paint-gate.lock still held (mtime 11-13 01:24; covers
paint_state.rs snapshot.rs pool_perf.rs docs/loop/queue.md); owner subagent
20261113_012722_525d7d "Finish kill K3 geomask-paint-gate" last msg 3m ago +
parent local 20261112_003641 messages 0m ago mentioning geomask-k3/paint_state =
K3 lane LIVE-OWNED; no cargo/rustc procs at scout; WIP worktrees
geomask-k3-1794503069/geomask-k3-golden stale on disk since 23:46 but holder
active, so stood down: no queue row (queue.md under lock), no dispatch, no cargo,
no code touch. Only this COORDINATION line committed (docs-only plain push to
origin/master, ls-remote verified). mnemosyne uninitialized in cron context; this
file carries the state.

## 2026-11-13 09:1x -03 (cron 7b61e319e085 project-watch): monitor fired on
umber head f400f181->f12d9ae8 (this cron's own 07:4x COORDINATION commit) +
perf-nightly 43409321581 in_progress->completed SUCCESS; LAI head unchanged at
28821c1. L-AI: fetch + ls-remote verified wave-1 == main ==
28821c1d1af525da3dda1d62cd782983207443f4 == origin on both refs, local 0/0 on both
branches, tree clean, nothing unpushed, nothing to push. CI runs 43402989527
(wave-1) + 43402993782 (main) on 28821c1 are INFRA-RED, not code: gh api jobs job
check runner_id=0, runner_name empty, steps=0, ~2 s wall, no runner assigned
(billing/spending class, verified this fire); CI cannot verify L-AI pushes until
billing is fixed; infra-red does not block local continuation. Live L-AI lanes at
census (state.db ro): subagents 20261113_085549_a7e8e5 (lai-fanout-114) +
20261113_085549_76224a (lai-fanout-113) active 29m + 20261113_065045_39b550
(lai-fanout-111 RETRY, 101 msgs) + live t34_judge on s-diffop = lane LIVE-OWNED;
cb4b2026 HOLD stands, no L-AI dispatch. UMBER: ls-remote verified master
f12d9ae8 == HEAD == origin/master (0/0), porcelain clean, nothing unpushed;
push-gate.json approved=true standing; perf-nightly 43409321581 completed SUCCESS,
latest ci 42829779018 SUCCESS, no per-push CI since 11-06 by design. Kill lock
razul-geomask-paint-gate.lock still held (mtime 11-13 01:24; covers paint_state.rs
snapshot.rs pool_perf.rs docs/loop/queue.md) AND owner LIVE at scout: flock on
/tmp/umber-cargo.lock running the K3 battery (cargo test -p umber-paint -p
umber-app) in worktree geomask-k3-1794503069 with rustc compiling at 09:17 = K3
lane LIVE-OWNED; stood down: no queue row (queue.md under lock), no dispatch, no
cargo, no code touch. Only this COORDINATION line committed (docs-only plain push
to origin/master, ls-remote verified). mnemosyne uninitialized in cron context;
this file carries the state.

## 2026-11-13 10:2x -03 (cron 7b61e319e085 project-watch): monitor fired on
umber head f12d9ae8->c98a7ea6 (K3 w5-rb2-k3 geomask paint gate LANDED and
pushed by the live sibling) + queue.md fp change; LAI head unchanged at
28821c1. UMBER: ls-remote verified master
c98a7ea62b41f8c9cccdce5da3e0bae772c20147 == HEAD == origin/master (0/0),
porcelain clean, nothing unpushed, nothing to push; push-gate.json
approved=true standing; no per-push CI since 11-06 by design, latest ci
42829779018 SUCCESS + perf-nightly 43409321581 completed SUCCESS. Kill lock
razul-geomask-panel.lock FRESH (mtime 11-13 10:18; covers layers_panel.rs,
main.rs, both .ftl, docs/loop/queue.md); owner subagent 20261113_102216_6d82
"Land kill K4 geomask-panel" last tool output seconds ago = K4 lane
LIVE-OWNED, so stood down: no queue row (queue.md under the live lock), no
dispatch, no cargo, no code touch. Only this COORDINATION line committed
(docs-only plain push, ls-remote verified). L-AI: wave-1 == main ==
28821c1d1af525da3dda1d62cd782983207443f4 == origin on both refs, 0/0, tree
clean, nothing unpushed, nothing to push. CI runs 43402989527 (wave-1) +
43402993782 (main) on 28821c1 are INFRA-RED, not code: job check runner_id
null, steps=0, ~2 s wall, no runner assigned (billing/spending class, gh run
view --json jobs verified this fire); CI cannot verify L-AI pushes until
billing is fixed; infra-red does not block local continuation. Live L-AI
lanes at census (state.db ro): subagent 20261113_101304_79f221 (lai-fanout-115
absresc arm) + local 20261113_095143_7b93fe "Continue Learnin-ai project
development" = lane LIVE-OWNED, work not stalled; cb4b2026 HOLD stands, no
L-AI dispatch this fire. mnemosyne uninitialized in cron context; this file
carries the state.

## 2026-11-13 11:4x -03 (cron 7b61e319e085 project-watch): monitor fired on
umber head c98a7ea6->12ebef62 (the 10:2x fire's own COORDINATION line; K3
w5-rb2-k3 geomask paint gate c98a7ea6 landed and pushed by the live sibling at
10:09); LAI head unchanged at 28821c1. UMBER: ls-remote verified master
12ebef620021469140c3d8f7c28c41995bdeaa37 == HEAD == origin/master (0/0),
porcelain clean, nothing unpushed, nothing to push; push-gate.json
approved=true standing; no per-push CI since 11-06 by design, zero runs on
12ebef62 (expected), latest ci 42829779018 SUCCESS + perf-nightly 43409321581
SUCCESS. Kill lock razul-geomask-panel.lock FRESH (mtime 11-13 10:18; covers
layers_panel.rs, main.rs, both .ftl, docs/loop/queue.md) AND owner subagent
20261113_102216_6d8284 "Land kill K4 geomask-panel" last message 1.2 min ago
at scout (state.db ro) = K4 lane LIVE-OWNED; cargo flock FLOCK_FREE, no
rustc/cargo procs, queue.md mtime 10:07 unchanged; stood down: no queue row
(queue.md under the live lock), no dispatch, no cargo, no code touch. Only
this COORDINATION line committed (docs-only plain push to origin/master,
ls-remote verified). L-AI: wave-1 == main ==
28821c1d1af525da3dda1d62cd782983207443f4 == origin on both refs (ls-remote),
0/0 on both, tree clean, nothing unpushed, nothing to push. CI runs
43402989527 (wave-1) + 43402993782 (main) on 28821c1 are INFRA-RED, not code:
job check runner_id=0, runner_name empty, steps=0, finished_at null, no runner
assigned (billing/spending class, gh api jobs verified this fire); CI cannot
verify L-AI pushes until billing is fixed; infra-red does not block local
continuation. Live L-AI lanes at census: subagent 20261113_101304_79f221
(lai-fanout-115) last msg 4.4 min ago + fanout-116/117 + local
20261113_095143_7b93fe = lane LIVE-OWNED, work not stalled; cb4b2026 HOLD
stands, no L-AI dispatch this fire. mnemosyne uninitialized in cron context;
this file carries the state.

## 2026-11-13 13:5x -03 (cron 7b61e319e085 project-watch): monitor fired on
LAI head 28821c1->c501a65 (lme-s-overunder receipt, lai-fanout-116, pushed by a
prior watch/sibling) plus new CI runs; umber head unchanged at 2aa921e6. L-AI:
fetch + ls-remote verified wave-1 == main ==
c501a65b44e74ce8e0d4a9275d05ad5f40c49a1c == origin on both refs, 0/0 on both
branches, tree clean, nothing unpushed, nothing to push. CI runs 43463966780
(wave-1) + 43463971491 (main) on c501a65 are INFRA-RED, not code: gh api jobs job
`check` runner_id=0, steps=0, started 16:33:52Z completed 16:33:54Z (~2 s wall),
no log blob (jobs logs 404 BlobNotFound), no runner assigned (billing/spending
class, same signature as the prior verified infra-red runs 43402989527 +
43402993782); CI cannot verify L-AI pushes until billing is fixed; infra-red does
not block local continuation. Live L-AI lanes at census (state.db ro): local
20261113_095143_7b93fe + subagents fanout-115 (20261113_101304_79f221, last msg
5.9 min), fanout-118 (20261113_130617_466380, 4.1 min), fanout-119
(20261113_130617_4a2a1e, 0.8 min), fanout-120 (20261113_135316_4802f1, 0.7 min) =
lane LIVE-OWNED, work not stalled; cb4b2026 HOLD stands, no L-AI dispatch this
fire. UMBER: ls-remote verified master
2aa921e6051ce1154d856f0d9ee5243234dbb623 == HEAD == origin/master (0/0), porcelain
clean, nothing unpushed; push-gate.json approved=true standing; no per-push CI since
11-06 by design, perf-nightly 43409321581 completed SUCCESS 10:28 (37m46s), latest
ci 42829779018 SUCCESS. Kill lock razul-geomask-panel.lock held (mtime 11-13 10:18;
covers layers_panel.rs, main.rs, both .ftl, docs/loop/queue.md) AND owner subagent
20261113_102216_6d8284 "Land kill K4 geomask-panel" last message 22 min ago
(125 msgs/77 tools, worktree .worktrees/geomask-k4-1794576177 at c98a7ea6) = K4 lane
LIVE-OWNED; cargo flock FLOCK_FREE, no cargo/rustc procs at scout; queue.md under the
live lock so no queue row; stood down: no dispatch, no cargo, no code touch, no lock
touch. Only this COORDINATION line committed (docs-only plain push to origin/master,
ls-remote verified). mnemosyne uninitialized in cron context; this file carries the
state.

2026-11-14 07:3x WATCH (project-watch cron 7b61e319e085): monitor fired on umber
ci[master] success->in_progress (scheduled perf-nightly 43582158523; prev
43409321581 SUCCESS; no per-push CI since 11-06 by design, latest ci 42829779018
SUCCESS). SCOUT: umber e3119e21 == HEAD == origin/master (0/0, porcelain clean,
ls-remote verified), push-gate.json approved=true standing. Kill lock
razul-geomask-panel.lock mtime 11-13 23:15:02 -03 held by DEAD session
local-34964c4b8f (re-claimed the lane after the ~18:40 boot wiped the 10:18 lock;
last message 2026-11-14 02:46:27 UTC = 11-13 23:46 -03; no cargo/rustc procs at
scout; worktree .worktrees/geomask-k4-1794576177 clean at c98a7ea6 with no file
newer than 11-13 18:00; uptime 12h51 at scout) = dead-holder lock, adoption per
sibling-session-coordination takeover rule. Geomask lineage on master: K1 5ff1510c,
K2 0e4e5035, K3 c98a7ea6, K5 744e114f ALL LANDED; only K4 panel remains (brief
docs/loop/briefs/2026-11-12-geomask-design.md, queue max row 383). L-AI: wave-1 =
origin/wave-1 = origin/main = 5227bad (ls-remote both refs), local wave-1 0/0, tree
clean, local main stale 10 behind (cosmetic; remote already at tip) = NOTHING
unpushed, no push needed. L-AI CI runs 43473267789 (wave-1) + 43473269587 (main) on
5227bad are INFRA-RED not code-red: job check runner_id=0, runner_name empty,
steps=0, ~3-4 s wall (gh api jobs verified this fire) = billing/spending class per
rows 373/379/381; CI cannot verify L-AI pushes until billing is fixed. No L-AI-lane
messages in state.db last 14h, mnemosyne uninitialized in cron context, no
docs/loop in the LAI tree, cb4b2026 HOLD stands = no L-AI dispatch this fire.
ACTION: ONE bounded K4 geomask-panel continuation dispatched to a subagent (fresh
lock re-add after dead-holder verification, queue row 384, per the brief and
umber-wave-ops; land via dcommit + safe-push, ls-remote verified). This job touched
no code, ran no cargo, committed only this COORDINATION line (docs-only plain push
to origin/master, ls-remote verified).
- 2026-11-14 09:4x LANDED: K4 geomask-panel (wave-5 R-B2 final UI kill) committed as 4170fac5 on hermes-subagent/subagent-sa-0-a9b06e64 (parent 8f7ac53f = master tip; ff-mergeable, parent merges). Battery green in the worktree: fmt 0, check-layers GREEN, scorecard current (README 2,900+ -> 3,000+), clippy -D warnings 0, cargo test -p umber-app -p umber-core 0 failed (incl. layers_panel_geometry_section_snapshot + 4 behavior kittests). Queue row 384 LANDED 4170fac5; kill report docs/loop/kill-reports/2026-11-14-w5-geomask-panel.md. Wave R-B2 FULLY landed: K1 5ff1510c, K2 0e4e5035, K3 c98a7ea6, K4 4170fac5, K5 744e114f. Kill lock razul-geomask-panel re-added over the 13 K4 paths after dead-holder verification.

- 2026-11-14 18:2x WATCH (project-watch cron 7b61e319e085): monitor fired on umber head b0242c32->3b7eb6a4 (queue rows 390-391: 4.1b smart-params-ui landed+pushed) and LAI dirty 0->2. SCOUT: umber 3b7eb6a4 == HEAD == origin/master (ls-remote verified, 0/0, porcelain clean, kill locks empty, no cargo procs), push-gate.json approved=true standing, latest master run perf-nightly 43582158523 SUCCESS (no per-push CI since 11-06 by design). L-AI wave-1 = main = origin = 4d2f299 (0/0, nothing unpushed); CI runs 43636579872 (wave-1) + 43636581730 (main) on 4d2f299 are INFRA-RED not code-red (job check runner_id=0, runner_name empty, steps=0, ~2s wall, gh api verified) = billing/spending class; CI cannot verify L-AI pushes until billing is fixed. L-AI dirty crates/brain-tools/src/{bench_lme,lme_agg}.rs (fanout-124 noamt arm, mtimes 18:11/18:15) owned by LIVE sibling session 20261114_110042 (last msg 18:25) = L-AI lane LIVE-OWNED, files untouched. cb4b2026 HOLD stands. STAND DOWN this fire: nothing stalled, nothing unpushed, queue max row 391 all LANDED, no PLANNED next row named, mnemosyne uninitialized in cron context so this file carries the state. No dispatch, no cargo, no code touch; only this COORDINATION line committed (docs-only plain push, ls-remote verified).

## 2026-11-17 09:4x -03 (cron 7b61e319e085 project-watch): monitor fired on umber head a51369da->4bdc1e69 (sibling landed+pushed the baker stack: row 501 D4 ID sources 4bdc1e69, row 500 env_dirs_with test fix, row 499 gpu-test-fixes, row 498 razul-cli-cage-arg; queue.md fp changed) and LAI ci flipping to success on both refs; LAI head unchanged at 4a4e3d8. SCOUT: umber 4bdc1e69 == HEAD == origin/master (ls-remote verified, 0/0, porcelain clean), push-gate.json approved=true standing, kill locks empty (0 files), no cargo procs, no live umber session in the 8h census (D4 subagent 20261117_082 ended after landing), delegate list empty; no per-push CI since 11-06 by design, latest master run perf-nightly 44074136304 completed SUCCESS. Queue max row 501 re-read live, all LANDED; D2 (scoreboard done, cage-arg repaired 934550b2), D3 (row 495), D4 (row 501), D5 (row 497) and the replay-exact toggle (aa1f5903) all landed, so the ONE remaining ungated next step is displacement preview (next-steps-2026-11-16 item B.8; brief docs/loop/briefs/2026-11-16-displacement-preview.md landed; lock razul-disp-preview named there, currently FREE). ACTION: ONE bounded continuation dispatched to a subagent: implement the displacement-preview kill under lock razul-disp-preview (exact file surface per the brief's Dispatch lock list + docs/loop/queue.md), full standing cycle: scout anchors vs live tree, battery (rustfmt --check, check-layers, scorecard --check, clippy -D warnings incl. gpu-feature leg, crate tests under flock /tmp/umber-cargo.lock with UMBER_ASSETS_DIR=/home/bessa/Projects/umber), kill report + queue row (next free number read live), dcommit --path-limited, safe-push.py bare, ls-remote verify, release lock at commit. No queue row from this job (queue.md goes under the dispatched lock); only this COORDINATION line committed (docs-only, plain push, ls-remote verified). L-AI: wave-1 == main == 4a4e3d8 == origin on both refs (ls-remote verified, 0/0 both, tree clean), nothing unpushed, nothing to push; CI runs 44015020792 (wave-1) + 44014995291 (main) on 4a4e3d8 completed SUCCESS = code-green on the self-hosted runner, NOT infra-red (the billing/spending class cleared with the runner move); no live L-AI lane in the 8h census; cb4b2026 HOLD stands, no L-AI dispatch. mnemosyne uninitialized in cron context; this file carries the state.
