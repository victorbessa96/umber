# 2026-12-01 control screenshot + desktop harness

Status: REVIEW SHIP (`deleg_dfc0f093`, zero findings); landing in progress. The origin hash and remote read-back are recorded below after `safe-push.py`.

## Scope

Lock `razul-dogfood-control-fixes` (extended once to include `README.md` for the scorecard test-count bump):

- `crates/umber-app/src/main.rs`
- `scripts/desktop_checks.py`
- `docs/loop/briefs/2026-12-01-control-screenshot-desktop-harness.md`
- `docs/loop/kill-reports/2026-12-01-control-screenshot-desktop-harness.md`
- `README.md`

## What changed

- `viewport.screenshot` requests now carry a monotonically increasing generation in `egui::UserData`. `Event::Screenshot.user_data` is downcast to that generation and completes only the matching live reply; stale, duplicate, missing, and wrongly typed events cannot complete or clear another request.
- The initial arm no longer double-queues a capture in the same UI pass. A missing event expires at `control::UI_REPLY_TIMEOUT`; `next_retry` gates capture COMMANDS as well as `request_repaint_after` wakeups, so unrelated continuous UI frames cannot spin one capture per frame.
- `ui.inspect` exposes effective/native `pixels_per_point` and content origin. The desktop harness uses that uniform scale for UV strokes, activates `view.viewport_preset_2d` when compact layouts park the UV tab, and asserts every synthesized point is inside the transformed UV rect.
- Quit-guard clicks use current frame center plus measured logical offsets times actual ppp, then rebase after a real resize. Dialog dismissal is detected in the title/body region rather than by global frame diff, which left a false residual after a real fractional-scale Cancel.

## Review history

- `deleg_cb3987c4`: BLOCK on unbounded retry, initial double-arm, and UV/dialog coordinate transforms.
- `deleg_08d96e1c`: BLOCK on missing `UserData` correlation, retry pacing, and the same coordinate defects. Reconciled as duplicate requirements, not a separate lane.
- `deleg_dcff5f05` (implementation): died on NVIDIA HTTP 429 after partial edits. The parent verified the bytes on disk, finished the retry command gate, corrected two test-fixture timing pins, and fixed the fractional UV-tab/dismissal-detector defects found by live probes.
- `deleg_dfc0f093`: **SHIP**, zero findings.

## Verification on the current bytes

- `cargo fmt --check -p umber-app`: clean.
- `cargo check -p umber-app --all-targets`: clean.
- `cargo clippy -p umber-app --all-targets -- -D warnings`: clean.
- `UMBER_ASSETS_DIR=/home/bessa/Projects/umber cargo test -p umber-app --quiet`: all listed binaries green, including 326 lib tests and 951 bin tests; 0 failed. Seven `screenshot_correlation_tests` cover generation matching, stale/missing/wrong user data, initial single-arm, next-retry command gating, expiry plus stale event on a later request, and duplicate events.
- `python3 scripts/check-layers.py`: GREEN (16 crates).
- `python3 scripts/scorecard.py`: README test count regenerated to 3,383; `--check` current.
- `python3 scripts/parity.py --check`: current.
- `python3 -m py_compile scripts/desktop_checks.py` and `git diff --check`: clean.
- `python3 scripts/desktop_checks.py --coordinate-self-check`: PASS 14 cases, crossing two logical window sizes with ppp 1.0, 1.34375, and 2.0.

## Real desktop evidence

All three Xvfb legs ran `scripts/desktop_checks.py` checks 1-4 with the bundled Xvfb/xdotool tools and returned 0:

| Scale | Initial frame | Resized frame | Evidence |
|---|---|---|---|
| 1.0 | 1400x900 | 1100x700 | CHECK 1-4 PASS |
| 1.34375 | 1881x1209 | 1478x941 | CHECK 1-4 PASS |
| 2.0 | 2560x1600 | 2200x1400 | CHECK 1-4 PASS |

Each leg proves: dirty close intercepted by a real `WM_DELETE_WINDOW` ClientMessage; Cancel keeps the process alive; Discard after resize exits 0 with `project.json` SHA unchanged; SIGTERM exits cleanly with no crash artifacts; a real xdotool UV drag sets `dirty=True` and saves `paint/tile-1001.png`; and `viewport.screenshot` returns a dimension-correct, nonuniform PNG. At ppp 1.34375, OCR independently placed Cancel/Discard text centers within one pixel of the computed click targets.

Physical KWin/Xwayland remains an environment blocker for synthetic pointer delivery: window focus and real WM_DELETE delivery work, but xdotool/cua synthetic strokes are not delivered. No physical PASS is claimed for those strokes; the identical product path passes on Xvfb.

## Landing checklist

- [ ] Record `deleg_dfc0f093` verdict here; disposition every finding.
- [ ] Append the next live `docs/loop/queue.md` row (never reuse a remembered row number).
- [ ] Path-limited `dcommit.py --kill-lock razul-dogfood-control-fixes` with one `--lock` per file.
- [ ] Verify the lock registry is empty for this kill, run `git log origin/master..HEAD --oneline`, then `scripts/safe-push.py`.
- [ ] Read back `git ls-remote origin master` and byte-compare every committed path against `git show HEAD:<path>`.
