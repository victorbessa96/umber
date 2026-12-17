# Kill report: E6 CLI flags + app-bundle parity check (research, docs-only)

- Date: 2026-12-17. Author: Razul (dragon-direct, lighter-process research per umber-wave-ops; no claw, no battery).
- Base/HEAD at authoring: `c95245817d7db3b57e14bb4bdf46dfbdb910fdcb` (== origin/master). Kill lock `e6-cli-parity` over the two new docs + `docs/loop/queue.md` only.
- Commission: `~/.hermes/state/active-hunts/umber-e6-cli-parity-2026-12-17.constraints.md` (cron `project-watch-lai-umber`, 2026-12-17 09:42 fire). Brief: `docs/loop/briefs/2026-12-17-e6-cli-parity.md`.

## Verdict

**PARTIAL.** The CLI exists and ships as its own cargo-dist archive; `bench --json PATH` + the JSONL protocol surfaces (agent/mcp/serve) are real. `--in-place` and global preference flags are ABSENT; there is no global machine-output mode (first-arg dispatch only); CLI-in-app-bundle is a DOCUMENTED v1 deferral (CLI stays in the cargo-dist archives; bundling is "a follow-up, not an oversight"). Consistent with batch-1's E6 PARTIAL (`docs/research/2026-12-15-absorption-parity-batch-1.md:99-102`), re-derived per surface at this HEAD.

## Current evidence with file:line anchors (re-derived at HEAD `c9524581`)

- Parser shape: hand-rolled first-arg dispatch (no clap); sole global flag `--version`/`-V` (`crates/umber-cli/src/main.rs:32-52`, `:46-49`; usage `:54-67`). 12 subcommands.
- Surface 1 `--in-place` ABSENT: zero in-place hits in umber-cli (docs/specs hits are unrelated design prose); explicit output paths everywhere — `main.rs:341-344` (bake-ao `<out.png>`), `:380-383` (bake-all `<out-dir>`), `:897-901` (export `<out-dir>`), `:63` (extract-spp `<out-dir>`); batch "output paths are taken as given" (`batch.rs:14-15`); import-asset copies bytes-untouched into the library dir, never overwrites the source (`import_asset.rs:27-31`).
- Surface 2 `--json` PARTIAL: per-command `bench --json PATH` — parse `bench.rs:118-147` (`:130`), write `:158-161`, usage `main.rs:66`; JSONL protocols by design — `main.rs:60-62` (agent/mcp/serve); `.abr` import one-JSON-line special case `main.rs:129-134`; human-text commands with no JSON form — `main.rs:168-176` (inspect), `:360-374` (bake-ao), `:952-958` (export). bench's flag is a per-command path/output flag, NOT a global machine-output mode.
- Surface 3 global preference flags ABSENT: no CLI config/prefs handling (grep clean; `agent.rs:1012`/`:1472` session project settings, `batch.rs:182-188` bake-transfer settings); app preference substrate GUI-exclusive — `crates/umber-app/src/preferences.rs:115` (struct), `:298` (load), `:306` (save), wired `umber-app/src/main.rs:151`, `:2423`; only app↔CLI wiring is `control.rs:8`/`:616`/`:633` spawning `umber-cli mcp` as a child; documented automation contract = JSON recipes (`docs/specs/cli-batch-design.md`).
- Surface 4 CLI-in-bundle PARTIAL/document-divergent: CLI ships as its own release artifact — `docs/specs/requirements.md:147` (app+CLI archives + installers + checksums + distribution manifest), `STATE.md:23`, `dist-workspace.toml` ([dist]); NOT in the desktop bundles — `.github/workflows/appimage-build.yml:32-38` (builds `-p umber-app`, stages only `target/release/umber`), `flatpak/org.umber.Umber.json.in:64-65` (builds `-p umber-app`, installs only `/app/bin/umber`; `"command": "umber"` `:6`); documented intent — `appimage/README.md:83-85`.
- Prior batch context honored: batch-1's E6 row flagged the flag surface unverified on 2026-12-15; this pass verifies it per surface and adds the bundle-inclusion evidence the batch-1 row left open.

## Gap analysis

1. `--in-place`: entire candidate missing (no flag, no in-place write path).
2. Global machine-output mode: absent; per-command JSON exists only on bench, protocols only on agent/mcp/serve.
3. Global preference flags: absent; no CLI-readable preference substrate (app store is GUI-exclusive).
4. In-bundle CLI: documented v1 deferral with a named follow-up — absorbing it means rewriting that decision, a packaging change.
5. UNVERIFIED: exact artcraft/TextureCraft semantics beyond the row-121 candidate wording (no external web per constraints).

## Target and acceptance criteria (future kill — NOT opened; Bessa-gated)

Exact lock wall: `crates/umber-cli/src/main.rs`, `crates/umber-cli/src/batch.rs`, `crates/umber-cli/src/import_asset.rs`, `crates/umber-cli/src/bench.rs`, `docs/loop/queue.md` (+ `crates/umber-app/src/preferences.rs` only if CLI-readable preferences land; packaging surfaces only as their own separately-approved packaging kill).

Proposed test names: `export_in_place_writes_next_to_source`, `in_place_output_byte_identical_to_explicit_out_dir`, `global_json_mode_emits_machine_readable_results`, `bench_json_path_output_unchanged_under_global_mode`, `cli_preference_flag_overrides_loaded_preferences` (substrate-decision-dependent), `appimage_stages_umber_cli`, `flatpak_manifest_installs_umber_cli` (CI-asserted).

Criteria: in-place byte-identical beside source with explicit-path behavior unchanged; global machine-output mode additive (human default byte-identical); preference flags only against a decided substrate; bundle inclusion only via a packaging kill updating the documented decision. Full detail in the brief.

## Verification plan

- This lane: docs gates only — `python3 scripts/check-layers.py`, `python3 scripts/scorecard.py --check`; anchors re-read at HEAD before writing (done; every cite above came from a live read this session).
- Future kill: standard wave battery at consumption + RED-GREEN on the named tests; the packaging kill additionally needs appimage-build + packaging CI green.

## Walls and non-goals

- No implementation code; no future kill opened here.
- No external web fetch; upstream semantics named UNVERIFIED.
- No pre-existing doc edited; one queue row appended (663).
- Non-goals: .spp writing / .sbsar execution, release/tag actions, public PRs, control-channel auth changes, GUI preference redesign.

## Runtime non-coverage

- No app launch, no cargo/build/test, no AppImage/Flatpak build or artifact inspection (manifests + workflow YAML read, not built bundles); no release artifact downloaded.
- All claims are structural code reads at HEAD `c9524581`; existing CLI tests read, not re-run. Ad-hoc verification only — not suite green.

## Disposition

LANDED docs-only: brief + this report + queue row 663, one batch commit under kill lock `e6-cli-parity`; push + origin read-back ride the standing safe-push gate (queue row 663 carries the live state). Verdict PARTIAL recorded; surfaces 1/3 ready-to-brief if Bessa greenlights, surface 2 delta = the global-mode decision, surface 4 stays deferred per documented v1 intent. Deviations: none. Owed follow-ups: Bessa ruling on the three flag candidates; the in-bundle-CLI deferral stands unless he greenlights a packaging kill.