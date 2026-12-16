# Kill brief: W-B4 lazy tile load (absorption A4)

Date: 2026-12-16. Author: Razul (dragon). Status: dispatch contract —
**DISPATCH-BLOCKED until W-B3's review verdict lands and its lock releases**
(paint_state.rs wall overlap: W-B3 touched `fill_quick_mask_tile` + the
quick-mask path in the same file).

## Source

Absorption brief item A4 (parity batch 1, `docs/research/
2026-12-15-absorption-parity-batch-1.md`, "A4 CLOSED" sub-batch answer):
TextureCraft #994/#519 — large projects open slowly; shared streaming
project tile payloads. Verdict: **ABSORB-candidate confirmed (bounded)** —
the loader IS eager: `open_project_at` runs `load_paint_tiles_reported`
synchronously at open for EVERY set ("planes of parked sets load too") plus
`load_quick_masks` in the same pass. Under Bessa's 2026-12-15 absorb
directive; wave D's "A4 streaming load" slot.

## Stale-anchor corrections (tree-verified at `fe239ce9`, 2026-12-16)

Every anchor below was read from the live tree before writing. Corrections
against the research doc and the dispatch context:

- `open_project_at` is **main.rs:4883**, NOT :4823 as the research doc cites.
- The persistence module is **`crates/umber-paint/src/persistence.rs`**, NOT
  `crates/umber-app/src/persistence.rs` (it moved with the engine
  2026-10-14; the research doc's bare "persistence.rs" is correct, the
  dispatch context's path was stale).
- Sidecar layout anchors: module docs persistence.rs:1-19,
  `paint_sidecar_dir` :29, `paint_tile_path` :39 (baseColor flat
  `paint/tile-<N>.png`), `paint_channel_tile_path` :49 (channel-nested).
  The research doc's "persistence.rs:24-44" range is approximate; the exact
  fns are the four named.
- `record_paint_capture` is **paint_state.rs:5131** (its "Not materializing"
  doc at :5152-5155 is the lazy-seam evidence the research doc cites).
- Still accurate at tip: `load_paint_tiles_reported` persistence.rs:1383,
  `load_quick_masks` :1961, `load_paint_tiles_reported` call site main.rs:4990,
  `load_quick_masks` call site main.rs:5000.

## Mission

Make project open O(manifest) instead of O(all sidecar PNGs) for the
combinatorial surface — v2 layer planes — without changing ANY open-time
observable: same pixels visible, same dormancy verdicts, same masks, same
save round trip. Bounded scope, three moves:

1. **Pending sidecar registry.** At open, `PlaneOwner::Layer(_)` planes are
   REGISTERED (sidecar path + provenance), not decoded. `PlaneOwner::Base`
   planes stay eager and byte-exact as today.
2. **Materialize on first touch.** A pending plane materializes (decode →
   size-check → publish → commit-hash) at the first of: a plane read, set
   activation, or a save — through the engine's existing lazy seams
   (`materialize_plane` paint_state.rs:3460 with its
   `plane_hard_cap_bytes` budget + OOM scope; `publish_plane` :4070).
3. **Shared streaming payload reads.** One `fs::read` per sidecar shared
   between decode and the blake3 commit hash (kills today's double-read:
   `collect_paint_tiles` decodes, then the publish loop re-reads the file for
   the hash, persistence.rs:1574-1579). Saves stage still-pending tiles by
   streaming their on-disk bytes through the existing two-phase commit — no
   decode, no re-encode, byte-identical round trip.

## Why Base stays eager (recorded judgment)

- `base_nonempty` (PaintLoadReport persistence.rs:389) feeds the §6.3
  dormancy arm `dormancy_for` (:1659, called main.rs:5092/:5114) and needs
  Base BYTES at open. Keeping Base eager preserves that arm byte-exact with
  zero new seams.
- The large-project blowup is layer planes (layers × channels × tiles under
  `paint/layers/<id>/<channel>/`); Base is one plane per tile.
- v1 projects are structurally unaffected: no mapping means `found` holds
  ONLY Base baseColor entries (persistence.rs:1505-1512 comment) — there is
  nothing layer-owned to make lazy, so the migration path cannot regress.
- Layer masks (`collect_paint_masks` :1360) and quick masks (`load_quick_masks`
  :1961, hash-checked json+bin pairs, one per set) stay eager in v1: both are
  small and gate strokes; lazy versions are recorded follow-up candidates if
  open-time profiling still shows weight after this lands.

## Design anchors (all verified at `fe239ce9`)

### The eager path being bounded

- `open_project_at` (main.rs:4883): builds `live` (:4977-4984), reads the
  manifest header (:4985-4988), then per paint session:
  `clear_layer_planes()` (:4989) → `load_paint_tiles_reported` (:4990) →
  `prune_layer_masks(&live)` (:4996) → `load_quick_masks` (:5000).
  Comment at :4970: "Every loaded set's ids (C2-9): planes of parked sets
  load too."
- `load_paint_tiles_reported` (persistence.rs:1383): `recover_paint_sidecar`
  (:874) → `collect_paint_tiles` (:1270 — walks flat/channel/layers dirs and
  DECODES every PNG via `decode_paint_png` :1232) → `collect_paint_masks`
  (:1360) → mapping/size resolution → publish loop (:1533): orphan-layer
  filter (:1536-1545, log "has no live layer; ignoring"), `base_nonempty`
  scan (:1547-1552), size-check skip, `publish_plane`, **re-read the sidecar
  for the blake3 hash** (:1574-1587), `mark_plane_committed` (:1585).
- Second caller: `umber-cli`'s agent session — `crates/umber-cli/src/
  agent.rs:1424-1426` (`clear_layer_planes` → `load_paint_tiles_reported` →
  `prune_layer_masks`). Signature-preserving changes cover it; no agent.rs
  edit is in scope.

### The lazy seams that already exist

- `materialize_plane` (paint_state.rs:3460): budget check against
  `plane_hard_cap_bytes` (:1315, `PLANE_HARD_CAP_BYTES` default :1676,
  test setter `set_plane_hard_cap_bytes` :3953) + `push_oom_scope` +
  `PaintThread` creation. Layer planes insert into `self.planes`.
- `publish_plane` (:4070): materialize → queue full-plane `WriteRegion` →
  clear `committed` → cache `Full` → bump revision. Works on any key; a
  pending key simply materializes first.
- `read_plane` (:3980): Layer-plane readback; today a missing key falls to
  the `retired` tombstone path. The pending check slots in BEFORE retired
  (pending ≠ retired).
- `set_active_set` (:1788): the single adoption point — `switch_active_set`
  (set_switch.rs:103, calls it at :110) and main.rs:3479/:4615/:4932 all
  route through it. Activation materialization lives here, so every switch
  path is covered without touching set_switch.rs/main.rs.
- `clear_layer_planes` (:3677): called at main.rs:2138 (fresh-doc path),
  main.rs:4989 (open), agent.rs:1424 (agent open). The pending-registry
  reset lives HERE, so all three call sites are covered untouched.
- `planes_present` (:3649): the presence oracle. Consumers: dormancy seeding
  (main.rs:5044-5053, :5092, :5114), vector seeding (main.rs:6847), material
  pick (main.rs:7774), fill-layer seeding (fill_layer.rs:504/:779/:2998/
  :3555), save census (persistence.rs:1064), `has_live_layer_plane`
  (persistence.rs:945). Extending it to "materialized ∪ pending" keeps every
  consumer's answer identical to today's eager load.
- Save: `save_paint_tiles` (:987) → `commit_paint_tiles` (:1004): census
  loop over `planes_present()` (:1064), clean-skip [B1] by
  `plane_committed` dir+hash (:1073-1090, `same_project_dir` :923), else
  readback-and-encode. `mark_plane_committed` (paint_state.rs:3628) hashes
  FILE bytes, not pixels — a streaming-staged pending tile can take its
  commit mark without ever materializing.

### The invariants this kill must not break (the wall of truth)

1. **No stale pixel state.** `clear_layer_planes` runs BEFORE every load
   (main.rs:4989, :2138, agent.rs:1424); the pending registry resets with
   it. A pending entry never outlives its document. Orphan layer planes
   (saved plane, layer not in the loaded stack) are filtered at
   REGISTRATION time with the same log-and-skip rule (:1536-1545) — they
   never enter the registry.
2. **Parked-set planes stay correct.** A parked set's pending planes
   materialize as a whole set at activation (before the set is displayable)
   and at read; an activated set can never render empty or stale pixels.
   v1 synchronous whole-set materialization; async/progressive switch is a
   recorded follow-up, not v1 scope.
3. **Dormancy parity.** `planes_present()` includes pending registrations,
   so `planed`/`has_planes` (main.rs:5046-5053) and `dormancy_for`
   (:1659) see exactly today's answers at open: v2 project with layer planes
   seeds Clean, v1 with non-empty Base seeds Dormant, v1 empty Base seeds
   Dirty. `base_nonempty` unchanged (Base eager).
4. **Mask invariants.** `prune_layer_masks(&live)` (main.rs:4996) and quick
   mask restore (:5000) untouched; layer masks and quick masks stay eager.
5. **Budget honesty.** Touch-materialization goes through `materialize_plane`
   with the existing cap + OOM scope. A budget refusal leaves the plane
   PENDING (never silently empty), logs loudly, and retries on the next
   touch (§1.3 precedent).
6. **Save round trip.** An open→save with no touch stages every pending tile
   by streaming its on-disk bytes through the existing two-phase commit
   (stage → manifest → apply → sweep); the manifest never loses a tile; the
   reopened project is byte-identical.

## Files (lock wall — touch nothing else)

- `crates/umber-paint/src/persistence.rs` (registry listing, single-read
  decode/hash, save streaming branch, report field)
- `crates/umber-paint/src/paint_state.rs` (pending registry field +
  accessors, read/activate/clear seams, `planes_present` extension)
- this brief + `docs/loop/kill-reports/2026-12-16-wb4-lazy-tile-load.md`

NOT in the wall: `main.rs`, `agent.rs`, `set_switch.rs`, `fill_layer.rs`,
`quick_mask.rs`. The design holds with the two engine files alone — every
app-side seam routes through `set_active_set` / `clear_layer_planes` /
`planes_present` / the unchanged `load_paint_tiles_reported` signature. If
the claw finds a seam that genuinely requires an out-of-wall edit, it STOPS
and reports the mismatch as owed; it does not edit.

## Acceptance criteria

Engine API (umber-paint):

1. `load_paint_tiles_reported` registers layer planes as pending instead of
   decoding them; `PaintLoadReport` gains `pending: usize`; `restored` keeps
   counting eager Base restores; the function logs "layer planes pending: N"
   itself (main.rs's "paint restored" line stays as-is).
2. A bytes-based decode (sibling of `decode_paint_png` :1232 or a refactor of
   it) lets ONE read per sidecar serve decode + blake3 hash on both the eager
   open path and the lazy materialize path.
3. `read_plane` materializes a pending plane on first read (decode → size-
   check with the existing skip rule → publish → commit-hash from the same
   buffer → drop pending), then reads back exactly as today.
4. `set_active_set` materializes the activating set's pending planes as a
   whole set; budget refusals log + stay pending.
5. `clear_layer_planes` resets the pending registry.
6. `planes_present` returns materialized ∪ pending (doc updated); a pending
   key published to (fill/stroke/publish path) drops its pending entry —
   `publish_plane`/`materialize_plane` own that.
7. `commit_paint_tiles` stages still-pending tiles by streaming on-disk
   bytes (no decode, no re-encode) and takes their commit mark via
   `mark_plane_committed` (hash over file bytes); the clean-skip path then
   covers them like any committed plane.

Tests (RED first, exact names; persistence.rs test module unless noted):

- `lazy_open_registers_layer_planes_without_decoding` — multi-layer fixture
  (≥2 layers, ≥2 channels, ≥2 tiles): open; `report.pending == N`; zero
  materialized Layer planes; Base restores unchanged.
- `read_plane_materializes_pending_plane_with_exact_bytes` — first read
  returns the sidecar's exact pixels; pending entry gone; second read hits
  the materialized plane.
- `open_then_untouched_save_preserves_layer_planes_byte_identically` — lazy
  open → `save_paint_tiles` with no touch → reopen: every layer-plane
  sidecar byte-identical; the planes are STILL pending after save (proves
  the streaming branch, not a materialize detour).
- `set_activation_materializes_parked_set_planes` — two painted sets;
  activate the parked one; every tile reads exact bytes; no empty read.
- `clear_layer_planes_resets_pending_registry` — after clear: no pending,
  no layer keys in `planes_present`.
- `orphan_layer_planes_never_register` — plane for a layer id outside
  `live`: skipped with the existing log rule; registry holds nothing for it.
- `budget_refusal_keeps_plane_pending` — `set_plane_hard_cap_bytes` below
  the plane size (:3953 is the test seam): touch → None + still pending;
  raise cap; touch again → exact bytes.
- `dormancy_inputs_unchanged_with_pending_planes` — at open, before any
  read, `planes_present()` contains the pending layer-plane keys (the exact
  input the dormancy seeding consumes); the existing dormancy tests (the
  `base_nonempty: true` fixture at persistence.rs:2413 and friends) stay
  green unmodified.
- `single_read_shared_between_decode_and_commit_hash` — the bytes-decode
  unit + an open-path assertion that each sidecar is read exactly once
  (instrumented counter if a precedent exists; otherwise the
  hash-from-same-buffer structure is the assertion, recorded in the report).

App-side wiring: NONE (by design — the wall above). The claw re-verifies
every anchor above before editing; any anchor that no longer matches stops
the edit and reports the mismatch as owed.

## Walls

- **Zero-cargo**: no `cargo fmt`/`clippy`/`test`/build from the claw. The
  dragon runs the battery at consumption.
- Do not commit. Do not touch `docs/loop/queue.md`. No new dependencies.
  Do not run the app.
- Only the files in the lock wall; out-of-wall seam needed = stop + report.
- No behavior change to: Base load, layer masks, quick masks, v1 (no-mapping)
  projects, the save manifest format, the dormancy verdicts, the undo
  journal.

## Report

`docs/loop/kill-reports/2026-12-16-wb4-lazy-tile-load.md`: what changed
(file:line anchors), gates-not-run declaration (zero-cargo wall), UNVERIFIED
list, deviations from spec with rationale, owed follow-ups (recorded: async
set-switch materialization, lazy layer masks, lazy quick masks, and the
open-time before/after measurement that proves the win on a multi-set
fixture).

## Lane

Author claw: opencode default lane (`deepseek-v4.1-flash-free`) per wave-mode
dispatch rules; if lanes are dead at dispatch time, dragon-direct under the
same lock + battery discipline (recorded per standing rules). Cross-review
per standing rules (different family when the lane is healthy; else the
combined same-family seat with the source-verified evidence rule, recorded).
Battery at consumption: full app + umber-paint suites, strict clippy
`-D warnings`, layers/scorecard, fmt — under `flock` with `UMBER_ASSETS_DIR`.