# Kill report: W-B4 lazy tile load (absorption A4) — LANDED

Date: 2026-12-16. Status: **CONSUMED 2026-12-16 — battery run, gates
green (two recorded findings, neither a W-B4 code defect: the scorecard
README span owed an out-of-wall rewrite — FIXED at landing via
`scripts/scorecard.py`; one umber-cli test fails under the battery's
`UMBER_ASSETS_DIR` value — pre-existing env incompatibility, corrected-root
run 165/0). Five in-wall fixes applied at consumption. Review disposition:
SHIP. LANDED 2026-12-17 under the lock; queue row follows; safe-push +
origin read-back are the gate.**
Brief: `docs/loop/briefs/2026-12-16-wb4-lazy-tile-load.md`.

Lane record: implemented as the delegated bounded zero-cargo continuation
under the `wb4-lazy-tile-load` kill-lock (registered at dispatch: the two
engine files + the brief + this report; `queue.md` untouched per the wall).
No claw dispatch, no out-of-wall edit, no commit, no cargo gate — the
dragon runs the battery at consumption (commands below).

## What changed (file:line anchors at the uncommitted tree)

### `crates/umber-paint/src/paint_state.rs`

- **`PendingPlane`** (:746) — the registry's value: `dir` (the project dir
  the sidecar was committed from — the clean-skip comparison + commit-mark
  provenance) and `sidecar` (the PNG path — decode source AND the
  untouched save's streaming source; a save-as streams from HERE, never
  from a target dir that holds no sidecar yet). Never holds pixel bytes.
- **`pending_sidecars` field** (:1312, init :1698) —
  `BTreeMap<(PlaneOwner, u16, String), PendingPlane>`, keyed like `planes`.
- **`materialize_plane` pending branch** (:3519-3533) — a pending key
  materializes from its sidecar, NEVER an empty plane; the budget check +
  OOM scope + retry-on-refusal live in the pending arm.
- **`materialize_pending_plane`** (:3601) — the one budget checkpoint (same
  cap + `push_oom_scope`/`await_oom_scope` shape as `materialize_plane`),
  decode (`crate::persistence::decode_paint_png`), the open path's size-check
  skip rule (refusal → loud log, entry dropped, NO plane — parity with the
  eager load's skip), plane + cache-thread creation, the whole-plane
  `WriteRegion`, `Full` cache dirt + revision bump, and the commit mark
  (blake3 over the sidecar's FILE bytes — a vanished file skips the mark
  loudly, the eager load's concurrent-delete rule). Budget refusal →
  `Err(PlaneBudget)`, entry STAYS pending (§1.3).
- **Registry accessors** (:3718-3775) — `register_pending_plane` (Layer-only,
  debug_assert), `is_plane_pending`, `pending_plane` (the save census's
  streaming branch reads the sidecar path from here), `pending_sidecar_count`,
  `pending_plane_keys`.
- **`set_active_set`** (:1816-1841) — the activating set's pending planes
  materialize as a whole set, BEFORE the set is displayable (invariant 2);
  refusals log + stay pending. Every switch path routes through here
  (`switch_active_set`, the shell's adopt points) — no switch site touched.
- **`read_plane`** (:4260-4285) — first touch materializes a pending plane
  BEFORE the retired tombstone path (pending ≠ retired); a budget refusal
  returns `None` and stays pending; a refused sidecar falls through to
  `None` like any never-materialized plane.
- **`planes_present`** (:3906-3933) — materialized ∪ pending (dedup guard);
  every consumer (dormancy seeding, version decision, save census, fill-layer
  gates, vector seeding, material pick) sees today's eager answers.
- **`clear_layer_planes`** (:3943-3950) — the registry resets with the
  document (all three call sites — main.rs:2138/:4989, agent.rs:1424 —
  covered untouched; invariant 1).
- **`publish_plane`** (:4392-4399) — a pending key published to drops its
  entry (criterion 6: the live publish wins; a TORN upload returns before
  the drop, so a refused publish never drops the entry).
- **`note_removed_layers`** (:3980-3988) — a removed layer's pending entries
  die with it (nothing to tombstone; the registry never outlives its layer).
  Runs BEFORE the `keys.is_empty()` gate (a pending plane has no
  materialized key).

### `crates/umber-paint/src/persistence.rs`

- **`PaintLoadReport.pending`** (:390) — layer planes registered pending at
  open (survived the orphan filter AND the active-set arm). `restored` keeps
  counting eager Base restores; `skipped` is Base-only at open (a pending
  plane's size check moved to its materialization).
- **`PendingPlaneSidecars`** (:1313) + **`collect_paint_tiles`** (:1334) —
  the flat/channel passes still DECODE (Base eager — its bytes feed the §6.3
  dormancy arm); the `layers/` pass only LISTS (sidecar paths, never bytes).
  Signature: `(LoadedPlaneSidecars, PendingPlaneSidecars)` — sole caller is
  the loader.
- **`load_paint_tiles_reported`** — the empty-sidecar branch counts pending
  registrations (:1480 — a layer-planes-only project must not take the
  clear branch); the v1 None branch extends `tile_ids` with pending tiles and
  replaces the `expect("found is non-empty here")` with a live-size fallback
  (:1604-1617 — hand-crafted shape only; a real v1 project carries no
  `layers/` tree); the REGISTRATION loop (:1625-1652) carries the orphan
  filter (same log-and-skip rule, moved from the publish loop) + the per-tile
  set resolution (the next save's mapping stays exact); the publish loop is
  Base-only now; the ACTIVE-SET arm (:1742-1772) materializes the active
  set's pending planes synchronously (invariant 2's parity — see Deviations);
  `report.pending` + the `"paint open: layer planes pending: N"` log
  (:1771-1772; main.rs's "paint restored" line untouched).
- **`commit_paint_tiles` streaming branch** (:1117-1150) — a still-pending
  tile stages by streaming its on-disk bytes through the existing two-phase
  commit: ONE `fs::read`, `stage_paint_bytes`, commit mark = blake3 of the
  same buffer. No decode, no GPU readback, no re-encode; the plane STAYS
  pending (criterion 7 + the test pins it). The clean-skip runs FIRST, so a
  later in-place save covers it like any committed plane. Save-as streams
  from the registry's sidecar path (the open dir's file — the target dir
  holds no sidecar yet), exactly as today's readback keeps pixels.
  `PaintSaveReport.read_back` stays 0 (§8 T20's observable).

### Tests (persistence.rs test module, exact names per the brief)

- `lazy_open_registers_layer_planes_without_decoding` (:4422)
- `read_plane_materializes_pending_plane_with_exact_bytes` (:4473)
- `open_then_untouched_save_preserves_layer_planes_byte_identically` (:4524)
- `set_activation_materializes_parked_set_planes` (:4590)
- `clear_layer_planes_resets_pending_registry` (:4645)
- `orphan_layer_planes_never_register` (:4679)
- `budget_refusal_keeps_plane_pending` (:4726)
- `dormancy_inputs_unchanged_with_pending_planes` (:4763)
- `single_read_shared_between_decode_and_commit_hash` (:4811)
- Shared fixture `LazyFixture`/`lazy_fixture` (:4306-4410): the brief's
  shape — 2 layers (7, 8), 2 channels (baseColor + height), 2 tiles
  (1001→"Body", 1002→"Cloak"), saved through the REAL save path. The tiles
  sit in sets NEITHER of which is a fresh session's active set, so the
  open-time active-set arm has nothing to do and every layer plane stays
  pending (the tests' "zero materialized" pins are honest).

Existing tests updated (mechanical, forced by the new field/semantics):
7 `PaintLoadReport` literals gained `pending: 0` (the six Base-only
fixtures + `layer_planes_round_trip_per_owner_with_orphans_ignored`, whose
`restored` moves 2→1 — its tile 1001 sits in the default set, the fresh
session's active, so the open-time arm materializes the layer plane and
`pending: 0`); `save_as_into_new_dir_keeps_every_plane`'s reopen
`restored` 3→1 (+`pending: 0`) and `save_writes_base_not_the_cache`'s
2→1 (+`pending: 0`) for the same reason. The dormancy fixtures
(`base_nonempty: true` pins) are otherwise UNMODIFIED and stay green —
`dormancy_inputs_unchanged_with_pending_planes` pins the pending-side input
that keeps them green.

## Gates NOT run (zero-cargo wall)

(SUPERSEDED at consumption 2026-12-16 — the battery ran; see
"Consumption battery" below. Kept as the implementation-pass record.)

No `cargo fmt`, `cargo clippy`, `cargo test`, or `cargo build` was run from
this implementation pass — the standing wall; the dragon gates at
consumption. Ad-hoc parse-level verification ran instead (scratch script,
removed after the run): `rustfmt --check`'s PARSE leg on both files — clean,
no syntax errors — plus structural pins (the nine test names, the registry
API surface, the lifecycle seams, the tree scope, the lock): all pass.
`rustfmt --check` also reports 11 FORMATTING diffs (8 persistence.rs, 3
paint_state.rs) — expected under the zero-cargo wall; the dragon's fmt leg
owns them at consumption (verify-kill.sh sweeps the dirty set). This is NOT
suite green: no compile, no test run — the compile battery is the real
proof. No commit. `queue.md` untouched. No new dependencies. The app was
not run.

Battery at consumption (per the brief's Lane section):

```
rustfmt --edition 2021 --check crates/umber-paint/src/persistence.rs crates/umber-paint/src/paint_state.rs
python3 scripts/check-layers.py
python3 scripts/scorecard.py --check
flock /tmp/umber-cargo.lock cargo clippy -p umber-paint -p umber-app -p umber-cli --all-targets -- -D warnings
UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber flock /tmp/umber-cargo.lock cargo test -p umber-paint
UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber flock /tmp/umber-cargo.lock cargo test -p umber-app
UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber flock /tmp/umber-cargo.lock cargo test -p umber-cli
```

(umber-app + umber-cli because the engine's public surface moved under them:
`collect_paint_tiles`'s return type, `PaintLoadReport`'s field, and the
agent session's load path. Expected minimum: umber-paint's existing count
plus the 9 new tests, 0 failed.)

## UNVERIFIED (nothing here was executed)

(All five items RESOLVED at consumption 2026-12-16 — resolutions noted
inline below; the list is kept as the implementation-pass record.)

- Every compile-level claim (borrows, types, the `&str == String` comparison
  in the active-set filter, the partial-move pattern in the commit-mark
  match arm) — the battery is the proof.
  → RESOLVED: clippy `--all-targets -D warnings` green over all three
  crates after four in-wall fixes (see "Consumption battery"); the
  `&str == String` comparison and the commit-mark match arm compile as
  written.
- The nine new tests' pass/fail — written, not run.
  → RESOLVED: all nine pass — `cargo test -p umber-paint` 236/0
  (HEAD 227 + 9); each test name verified present-and-passing in the run
  output.
- The budget-refusal arithmetic in `budget_refusal_keeps_plane_pending`
  (2 MiB Base targets + 1 MiB plane + 1 MiB new cache = 4 MiB prospective
  vs a 3 MiB cap) — derived by hand from `plane_bytes()`/`materialize_plane`'s
  formula, not measured.
  → RESOLVED: measured — the test passes (3 MiB cap refuses, entry stays
  pending; raised cap retries to exact bytes).
- The CLI test `saved_paint_survives_a_fresh_session`'s survival argument
  (the fixture stages a BLANK Base target — the census stages every target
  tile — so `restored >= 1` holds on reopen and `open["painted"] >= 1`
  passes; the layer plane materializes on the test's `paint_read`).
  → RESOLVED: the test passes under all three env configs (battery repo
  root, no env, corrected assets root).
- The agent session's `project_open` "painted" count semantics for a
  hand-crafted layer-planes-only project (no Base sidecar): `painted` would
  read 0 while planes sit pending. No real save produces that shape (a paint
  session always stages its Base target); recorded, not fixed.
  → STILL RECORDED (agent.rs is out of the wall; unchanged by consumption;
  stays in the owed follow-ups below).

## Deviations from the brief (with rationale)

1. **Open-time active-set materialization (the design completion).** The
   brief's criterion 1 registers ALL layer planes pending; the shell's open
   path calls `set_active_set` BEFORE `load_paint_tiles_reported`
   (main.rs:4932 vs :4990), so a pure register-only open would leave the
   ACTIVE set's planes pending — and invariant 2 ("an activated set can
   never render empty or stale pixels") + the mission's "same visible
   pixels" demand the displayable set's pixels at open. The loader therefore
   materializes the ACTIVE set's pending planes synchronously, whole-set
   (invariant 2's own "v1 synchronous whole-set materialization"), inside
   `load_paint_tiles_reported` — the only in-wall seam (main.rs is out of
   the wall). Parked sets stay pending; the win is unchanged (multi-set
   projects: open pays O(manifest + active set), not O(all sidecars)).
   Consequence recorded: `report.pending` counts what STAYS pending; the
   active set's open-materialized planes are in neither `restored` nor
   `pending` (criterion 1: `restored` keeps counting eager Base restores).
2. **Criterion 2's bytes-decode sibling is OUT OF THE WALL — recorded owed.**
   A bytes-based decode needs either a new pub fn in `umber-export/src/png.rs`
   (outside the lock wall — the lock system exists to guard shared-tree
   edits) or a `png` dependency in umber-paint (forbidden by the standing
   "no new dependencies" wall; Cargo.toml is outside the wall too). No
   bytes-based PNG decoder exists anywhere in umber-paint's dep tree
   (verified: umber-gpu/core/mesh/brush carry none; umber-export's reader is
   path-based). Per the brief's stop rule ("a seam that genuinely requires
   an out-of-wall edit → stop + report as owed, do not edit"), delivered
   instead: (a) the STREAMING save is true single-read (one `fs::read` serves
   stage + hash — criterion 7 in full); (b) `single_read_shared_between_decode_and_commit_hash`
   pins that structure per the brief's own fallback clause ("the
   hash-from-same-buffer structure is the assertion, recorded in the report");
   (c) the eager open path and the lazy materialization keep today's
   decode-then-hash-re-read structure (the lazy path's reads moved to touch
   time, off the open critical path). Follow-up: a `read_png_rgba8_bytes`
   sibling in umber-export (a one-function kill in ITS territory) + rewire
   `collect_paint_tiles`/`materialize_pending_plane` onto it.
3. **Layer-plane size skips move from open to first touch.** Criterion 3's
   decode→size-check→publish sequence means a pending plane's dims can't be
   checked without decoding — so `report.skipped` is Base-only at open, and
   a layer plane's mismatch surfaces loudly at its materialization (entry
   dropped, no plane — the open path's skip rule). Intended by criterion 3;
   recorded because it changes WHEN a torn layer sidecar is reported.
4. **`note_removed_layers` drops pending entries** (not named in the brief):
   invariant 1 ("a pending entry never outlives its document") demands it —
   a removed layer's pending plane has nothing to tombstone and must not
   linger in `planes_present` (the version decision + fill gates read it).
5. **v1 None-branch first-dims guard**: `expect("found is non-empty here")`
   became a live-size fallback — reachable only for a hand-crafted
   mapping-less project carrying a `layers/` tree (pending-only `found`).
   Degrades, never panics.
6. **Existing-test mechanical updates** (7 literals + 3 count assertions,
   itemized above) — forced by `PaintLoadReport`'s new field and criterion
   1's `restored` semantics. The dormancy fixtures stay green unmodified in
   substance (their `base_nonempty` arms are untouched).

## Owed follow-ups (recorded per the brief)

- Async/progressive set-switch materialization (v1 is synchronous
  whole-set; invariant 2's recorded follow-up).
- Lazy layer masks (`collect_paint_masks` stays eager — small, gates strokes).
- Lazy quick masks (`load_quick_masks` stays eager — hash-checked json+bin
  pairs, one per set).
- The open-time before/after measurement that proves the win on a
  multi-set fixture (the brief's perf pin — not run here; zero-cargo wall).
- The bytes-decode sibling + eager-path rewire (Deviation 2's owed seam).
- The agent session's `project_open` "painted" count: consider `restored +
  pending` (or a dedicated field) so the agent's census names pending planes
  (semantics note, UNVERIFIED item above).

## Consumption battery (2026-12-16, dragon consumption pass)

Commands exactly as this report's Lane section named them, under
`flock /tmp/umber-cargo.lock` (tests under
`UMBER_ASSETS_DIR=/mnt/hdd/data/Projects/umber`):

| Gate | First run | Resolution |
|---|---|---|
| `rustfmt --edition 2021 --check` (2 locked files) | RED — formatting diffs (expected under the zero-cargo wall, per the section above) | GREEN — fixed in place with `rustfmt --edition 2021` (in-wall) |
| `python3 scripts/check-layers.py` | GREEN — `layers: GREEN (16 crates)` | — |
| `python3 scripts/scorecard.py --check` | RED — README stale: `tests '3,300+' → '3,400+'`, `tests-exact '3,396' → '3,405'` | NOT FIXED — out of wall (finding 1) |
| `cargo clippy -p umber-paint -p umber-app -p umber-cli --all-targets -- -D warnings` | RED — 6 compile errors (4 distinct defects) | GREEN — exit 0, 0 warnings (fixes below) |
| `cargo test -p umber-paint` | — | GREEN — **236 passed / 0 failed** (HEAD 227 + 9 new; all nine names verified in the run output; 0-test harness = doc-tests) |
| `cargo test -p umber-app` | — | GREEN — **1,331 passed / 0 failed** (10 binaries + doc-tests) |
| `cargo test -p umber-cli` | 164/1 under the battery env | 165/0 under the corrected assets root — finding 2 |

### Findings (neither a W-B4 code defect)

1. **Scorecard README span — owed at landing (out of wall).** The +9 new
   tests move the tree count 3,396 → 3,405; HEAD's count (3,396) equals
   the README span, so the staleness is W-B4's, not pre-existing. The fix
   is `python3 scripts/scorecard.py` rewriting README.md's marked spans —
   README.md is outside the lock wall, so it stays owed for the landing
   commit (dcommit runs the scorecard and includes README.md).

2. **`agent::tests::library_list_step_replies_rows_over_the_real_dirs`
   fails under the battery's `UMBER_ASSETS_DIR=<repo root>` —
   pre-existing env incompatibility, not W-B4.** `starter_assets_dir()`
   (agent.rs:574-590) treats the env value as the assets root itself and
   `library_dirs` (agent.rs:626-634) joins `brushes/` onto it —
   `<repo root>/brushes` does not exist → 0 rows vs the ≥13 assertion.
   Isolation: the test passes with the env unset (in-tree fallback) and
   with `UMBER_ASSETS_DIR=<repo>/assets`; the FULL umber-cli suite is
   **165/0** under both (per-binary: 123+6+1+12+1+11+3+8). Under the
   battery env the suite is 164/1 — this test is the ONLY failure across
   all 8 binaries (`--no-fail-fast` verified). Precedent: the
   2026-11-24 obj-mtl kill report records the same correction ("after
   correcting the assets root to `/mnt/hdd/data/Projects/umber/assets`").
   agent.rs is outside the lock wall — recorded, not fixed. W-B4's own
   CLI surface (`saved_paint_survives_a_fresh_session`) passes under all
   three env configs.

### In-wall fixes applied at consumption (all inside the lock wall)

Compile defects (clippy RED → GREEN):

1. `paint_state.rs` `note_removed_layers` (E0593, :3988):
   `BTreeMap::retain` passes `(&K, &mut V)` — the closure took a single
   3-tuple; fixed to `|(own, _, _), _| *own != owner`.
2. `persistence.rs` v1-branch fallback (E0308, :1607-1617):
   `paint.target_size()` returns `(u32, u32)` but the destructure
   expected the sidecar's `(u32, u32, Vec<u8>)`; fixed by mapping the
   decoded plane's `(width, height)` and falling back to `target_size()`
   — both branches `(u32, u32)`. (Also drops the `.cloned()` of the
   whole payload tuple.)
3. `persistence.rs` tests ×2 (E0382, :4538-4539 and :4824-4825): the
   tuple expression moved `path` before borrowing it for the read; fixed
   by reading first, then constructing `(path, bytes)`.
4. `persistence.rs` untouched-save test (E0382 ×2, :4528-4529):
   `device`/`queue` moved into the first `PaintState::new` then reused
   at reopen; fixed with clones at the first construction (the fixture
   already clones them — `WgpuDevice`/`WgpuQueue` are Arc-backed).

Comment defect (adversarial-review finding, comment-only):

5. `read_plane_materializes_pending_plane_with_exact_bytes`'s commit-mark
   comment claimed "one read serves decode + hash" — false for the lazy
   materialization path (decode-then-hash-re-read, Deviation 2(c));
   corrected to match the recorded deviation. Comment-only; the paint
   suite reran green (236/0) and `cargo clippy -p umber-paint
   --all-targets -D warnings` stayed clean after the fix.

## Adversarial review disposition (2026-12-16) — SHIP

Bounded review of the exact uncommitted diff against the brief:

- **Acceptance criteria 1-7**: all met in code. Criterion 2's bytes-decode
  sibling is the recorded Deviation 2 — verified: `decode_paint_png` is
  path-based via `umber_export::png::read_png_rgba8(path)`, and
  umber-export's public PNG surface (write_png / encode_png /
  read_png_rgba8 / write_png16) carries NO bytes-based reader; the
  brief's stop rule applies and the owed follow-up stands. Criterion 3's
  "commit-hash from the same buffer" holds fully only on the streaming-
  save path (the lazy read path re-reads for the hash — the same
  recorded deviation); the test comment now says so (fix 5).
- **Invariants 1-6**: preserved. Orphan filter at registration (same
  log-and-skip); `clear_layer_planes` resets the registry (all three call
  sites route through it, untouched); activation materializes whole-set
  before displayable (plus the loader's open-time active-set arm,
  Deviation 1); `planes_present` unions pending with a dedup guard;
  budget refusal leaves the entry pending with the same cap +
  push/await-OOM-scope shape; the streaming save stages every pending
  tile through the two-phase commit. Clean-skip verified in code: it
  STAGES existing bytes (`report.staged += 1`) without reading back —
  which is why `staged: 6` = 2 Base clean-skip re-stages + 4 streamed
  pending planes, and the test comment is honest.
- **Test honesty**: the "zero materialized" pin is real (no commit mark
  + census length 6 = 2 Base + 4 pending); can-fail guards present
  (pending counts at every open, non-blank read assertions); the fixture
  saves through the REAL save path; the `single_read_...` test is the
  brief's own fallback-clause shape (hash-from-same-buffer on the
  streaming save), recorded as such in Deviation 2(b).
- **Public API seams**: `collect_paint_tiles`'s tuple return has exactly
  one caller — the loader (:1470, grep-verified); `PaintLoadReport`'s new
  field is populated at every literal site (clippy across the three
  crates proves completeness); the new engine surface (`PendingPlane`,
  `register_pending_plane`, `is_plane_pending`, `pending_plane`,
  `pending_sidecar_count`, `pending_plane_keys`) is additive — no
  existing signature changed.
- **One parity observation (pre-existing, NOT a W-B4 regression)**: the
  OOM backstop (`await_oom_scope` → `Err`) leaves the created plane in
  place while the pending entry stays — the next touch's
  `materialize_plane` short-circuits on `plane_exists`. The eager
  `materialize_plane` seam has the identical half-state shape today; the
  pending path copies that seam's structure per the brief (and sets
  `cache_dirty` only once pixels are actually queued — marginally
  tighter than the eager seam). Not blocking; candidate follow-up
  hardening if the driver-level OOM backstop ever fires in practice.
- **Report accuracy**: file:line anchors re-verified against the
  post-fix tree at consumption; shifted anchors corrected in place.
  Deviations 1-6 and the owed follow-ups stand as written; Deviation 2's
  no-bytes-decoder claim verified against umber-export's public surface;
  `collect_paint_tiles`' sole-caller claim grep-verified.

## Lock / commit state

`scripts/kill-locks.sh list` → `wb4-lazy-tile-load` HELD (4 files; untouched
by the consumption pass). All work still UNCOMMITTED (tree dirty: the two
engine files + this report). Consumption done: battery green (two recorded
findings, neither a W-B4 code defect), five in-wall fixes applied, review
disposition SHIP. Remaining for the landing: dcommit under the lock (the
two engine files + this report + README.md's scorecard spans), queue row,
safe-push, lock release — the landing session's moves, not this pass's.
