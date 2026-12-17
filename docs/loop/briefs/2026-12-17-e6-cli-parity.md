# E6 CLI flags + app-bundle parity check — brief (docs-only research)

Date: 2026-12-17. Author: Razul (dragon-direct, lighter-process research). Base `c95245817d7db3b57e14bb4bdf46dfbdb910fdcb` (HEAD == origin/master at authoring). Scope: absorption E6 row (`docs/loop/briefs/2026-12-15-texturecraft-blender-absorption.md:121`, parity batch `:182-190`, research batch-1 E6 row `docs/research/2026-12-15-absorption-parity-batch-1.md:99-102`): "CLI `--in-place`, `--json`, global preference flags; CLI ships in the app bundle (artcraft summary)". Four candidate surfaces evaluated separately against the live tree. No code, no behavior change.

## Verdict

**PARTIAL.** The CLI exists and ships (as its own cargo-dist archive, `docs/specs/requirements.md:147`); `bench --json PATH` is a real per-command output flag and agent/mcp/serve are JSONL protocol surfaces by design. But `--in-place` and global preference flags are ABSENT (no such flags exist; every command takes an explicit output path), there is NO global machine-output mode (first-arg dispatch only, `main.rs:32-52`), and CLI inclusion in the shipped app bundles (AppImage/Flatpak) is a DOCUMENTED v1 DEFERRAL — the CLI stays in the cargo-dist archives, bundling is "a follow-up, not an oversight" (`appimage/README.md:83-85`). Consistent with batch-1's E6 "PARTIAL" (`batch-1:99-102`), re-derived per surface at this HEAD.

## Current evidence with file:line anchors (re-derived at HEAD `c9524581`)

Surface 1 — CLI `--in-place`: ABSENT.
- Zero in-place hits anywhere in `crates/umber-cli/` (grep `in-place|in_place|inplace` across crate + docs/specs + README: only unrelated design prose — `falloff-custom-design.md:149`, `per-layer-pool-design.md:261` — not CLI surfaces).
- Every command takes an explicit output path: `bake-ao <out.png>` (`main.rs:341-344`), `bake-all <out-dir>` (`main.rs:380-383`), `export <out-dir>` (`main.rs:897-901`), `stencil <out.png>` (`main.rs:151-162`), `extract-spp <out-dir>` (`main.rs:63`); batch "Mesh and output paths are taken as given" (`batch.rs:14-15`).
- import-asset never overwrites the source: valid files are "copied bytes-untouched (`fs::copy`) into the per-user library dir" or `--library DIR` (`import_asset.rs:27-31`).
- Usage text carries no such flag (`main.rs:54-67`).

Surface 2 — CLI `--json`: PARTIAL (per-command flag + protocol surfaces; no global mode).
- Per-command path/output flag: `bench [--size N] [--rays N] [--json PATH]` — parse at `bench.rs:118-147` (`"--json" => json = Some(PathBuf::from(value)?)`, `bench.rs:130`), file write `bench.rs:158-161`, usage `main.rs:66`.
- JSONL protocol surfaces by design: `agent` (stdin/stdout JSONL, `main.rs:60`), `mcp` (`main.rs:61`), `serve` (token-auth loopback JSONL, `main.rs:62`).
- One special case: `import-asset --kind brush` on `.abr` prints ONE JSON outcome line (`main.rs:129-134`).
- NO global machine-output mode: `main.rs:32-52` dispatches on `args.first()` only — the sole global flag is `--version`/`-V` (`main.rs:46-49`). Human-text commands stay text: `inspect` (`main.rs:168-176`), bake-ao "wrote ..." (`main.rs:360-374`), export "wrote ..." (`main.rs:952-958`).
- Distinction the candidate wording forces: `bench --json PATH` is a per-command path/output flag, NOT a global machine-output mode.

Surface 3 — global preference flags: ABSENT.
- No global flags beyond `--version`/`-V` (`main.rs:32-52`; usage `main.rs:67`).
- No config/prefs handling in umber-cli (grep clean; `agent.rs:1012`/`:1472` are per-session project settings, `batch.rs:182-188` bake-transfer settings — neither is a CLI preference surface).
- The app's preference substrate exists but is GUI-exclusive: `preferences::Preferences` (`crates/umber-app/src/preferences.rs:115`, load `:298`, save `:306`), wired at `umber-app/src/main.rs:151`, `:2423`; umber-cli has no reference to it (the only app↔CLI wiring is `control.rs:8`/`:616`/`:633` spawning `umber-cli mcp` as a child).
- The documented CLI automation contract is JSON recipes + JSONL sessions, not global flags (`docs/specs/cli-batch-design.md`, "The contract" section).

Surface 4 — CLI inclusion in shipped app bundles: PARTIAL (documented divergence).
- CLI DOES ship — as its own artifact in the release matrix: `requirements.md:147` ("Windows/Linux app+CLI archives, shell/PowerShell installers, checksums, source archive, and distribution manifest"), `STATE.md:23`, `dist-workspace.toml` ([dist] cargo-dist, installers = shell + powershell).
- CLI is NOT inside the desktop bundles: the AppImage workflow builds `-p umber-app` and stages only `target/release/umber` (`.github/workflows/appimage-build.yml:32-38`); the Flatpak manifest builds `-p umber-app` and installs only `/app/bin/umber` (`flatpak/org.umber.Umber.json.in:64-65`; `"command": "umber"` `:6`).
- The exclusion is documented intent: "Only the `umber` binary ships v1. `umber-cli` stays in the cargo-dist archives; bundling it into the desktop AppImage is a follow-up, not an oversight." (`appimage/README.md:83-85`).

## Gap analysis

1. `--in-place` (surface 1): no flag, no in-place write path — every command requires an explicit destination. The whole candidate is missing.
2. Global machine-output mode (surface 2's delta): per-command `bench --json PATH` + JSONL protocols exist; a global flag making the human-text commands machine-readable does not.
3. Global preference flags (surface 3): no CLI preference surface at all; the app's preference store is GUI-exclusive and unreachable from the CLI binary.
4. In-bundle CLI (surface 4): not a silent gap — a documented v1 decision with a named follow-up. Absorbing it is a packaging change that would rewrite that documented decision.
5. UNVERIFIED: exact artcraft/TextureCraft semantics beyond the candidate wording (no external web per constraints); the absorption-brief row-121 wording is the only source, taken at face value.

## Target and acceptance criteria (FUTURE Bessa-greenlit kill — NOT opened here)

Exact lock wall: `crates/umber-cli/src/main.rs`, `crates/umber-cli/src/batch.rs`, `crates/umber-cli/src/import_asset.rs`, `crates/umber-cli/src/bench.rs`, `docs/loop/queue.md`; PLUS `crates/umber-app/src/preferences.rs` only if CLI-readable preferences are greenlit; PLUS packaging surfaces (`.github/workflows/appimage-build.yml`, `flatpak/org.umber.Umber.json.in`, `appimage/README.md`) only as their own separately-approved packaging kill.

Proposed test names: `export_in_place_writes_next_to_source`, `in_place_output_byte_identical_to_explicit_out_dir` (surface 1); `global_json_mode_emits_machine_readable_results`, `bench_json_path_output_unchanged_under_global_mode` (surface 2); `cli_preference_flag_overrides_loaded_preferences` (surface 3, only if the substrate decision lands); `appimage_stages_umber_cli`, `flatpak_manifest_installs_umber_cli` (surface 4, CI-asserted packaging checks).

Acceptance criteria: (1) in-place writes byte-identical output beside the source, explicit-path behavior unchanged; (2) a global machine-output mode makes every command's results machine-readable while the human default stays byte-identical; (3) preference flags only against a decided CLI-readable substrate — otherwise record N-A; (4) bundle inclusion only via a packaging kill that updates the documented v1 decision; no behavior changes ride along.

## Verification plan

- This research: `python3 scripts/check-layers.py` + `python3 scripts/scorecard.py --check` (docs gates); every anchor re-read at HEAD `c9524581` before writing (done — all cites above came from live reads this session).
- Future kill: standard wave battery at consumption (rustfmt, clippy -D warnings, `cargo test -p umber-cli` under flock, layers, scorecard), RED-GREEN per criterion on the named tests; the packaging kill additionally needs the appimage-build + packaging CI runs green.

## Walls and non-goals

- No implementation code in this lane; no future behavior-changing or packaging kill opened (Bessa greenlight required).
- No external web sources; upstream artcraft semantics stay UNVERIFIED and named.
- No edits to pre-existing docs; single queue append only (row 663).
- Non-goals: .spp writing / .sbsar execution (permanent walls), release/tag actions, public PRs, changes to the auth-first control channel, GUI preference-system redesign.

## Runtime non-coverage

- No app launch, no GUI session, no cargo/build/test, no AppImage/Flatpak build or artifact inspection: packaging claims are manifest + workflow-YAML reads, not built-bundle checks; no release artifact was downloaded.
- All CLI behavior claims are structural code reads at HEAD `c9524581`; existing CLI tests were read, not re-run. Ad-hoc verification only — not suite green.

## Disposition

Docs-only research landed with this brief + kill report `docs/loop/kill-reports/2026-12-17-e6-cli-parity.md` + queue row 663, one batch commit under kill lock `e6-cli-parity`; push + origin read-back ride the standing safe-push gate (queue row 663 carries the live state). Verdict PARTIAL recorded; surfaces 1/3 are the ready-to-brief targets if Bessa greenlights, surface 2's delta is the global-mode decision, surface 4 stays deferred per its documented v1 intent. Deviations: none. Nothing else in the tree touched.