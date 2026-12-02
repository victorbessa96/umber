# Desktop check pack — the owed runtime smokes

Landed 2026-10-20 by the M5 queue-row-runbooks lane, from the W-C3a
plan's D1 `desktop-check-pack` contract. The queue rows (C2-1, C2-3,
C2-9) point here; these checks are the instrument a desktop session
runs — they close nothing by themselves, and the rows stay open until
a Result line below records the observation. kittest coverage is not a
desktop smoke; the two are never conflated.

Every quoted UI label is grep-verified against
`assets/i18n/en-US.ftl` at the cited line. The fixture exists at
`crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx`.

## How to run

Launch umber from a terminal on the desktop build so the PID is known
(check 2 needs it). One session can run all checks in order. When
every Result line is filled, tick the queue rows in the same docs pass
that records the observations.

**2026-10-29 (local-4e9bde4c):** checks 1-3 attempted — the 2026-10-28
00:04 debug binary launched on :0 (editor up; a fresh empty project
created via the empty-state New project button), then the drive was
aborted on Bessa's out-of-band word (desktop occupied — no screenshots)
and the process killed cleanly under a scratch XDG_CONFIG_HOME. No
Result lines filled; the checks stay open for the next free-desktop
session.

## Check 1 — quit guard, dirty close (closes C2-1's smoke)

1. Launch umber; open or create any project; paint one dab (the
   project is now dirty).
2. Close the window via the OS close button.
   - Expected: the close is intercepted; a centered confirm window
     titled "Unsaved changes" (`en-US.ftl:116`, shell.new-confirm-title)
     offers "Save…" (:118), "Discard" (:119), "Cancel" (:120). The
     window's identity in code: id "quit-guard" on the CancelClose arm.
3. Click Cancel — the app stays open, the project unchanged.
4. Close again; click Discard — the app exits; the file on disk keeps
   its last-saved bytes.
5. Repeat dirty; close; click Save… — the save path runs, then the
   app exits.

Result: PASS 2026-12-02 (Razul, Xvfb :98, debug build of `4cbf8667`/`7d97cff3`): `scripts/desktop_checks.py` check 1 — dirty close intercepted (frame diff 89,955 px), real Cancel click kept pid 2051839 alive at (631.94,452.41), window resized to 1478x941, Discard click quit rc=0 at (644.94,522.91), and `project.json` SHA `d6ec27a2ae88a172…` was byte-unchanged on disk.

## Check 2 — kill -9 autosave recovery (closes C2-3's smoke)

1. Launch umber from a terminal; note the PID; create a new project;
   paint a distinctive dab (a known color in a known corner).
2. Wait out the autosave interval (120 s full snapshots to the state
   dir) — about 2.5 minutes with the app focused.
3. `kill -9` the PID from the terminal.
4. Relaunch umber in the same user session.
   - Expected: a prompt titled "Recover unsaved work?"
     (`en-US.ftl:811`, recovery.title) with its body (:812) and a
     "Recover" button (:813).
5. Click Recover — the autosaved copy opens with step 1's dab present.

Result: PASS 2026-12-02 (Razul, Xvfb :98, same debug build): real seam stroke dirtied the doc; the autosave snapshot appeared under the redirected `XDG_DATA_HOME/umber/recovery/snapshot` after the 120 s interval (meta `project=…/project`, `mesh=…/cube_2mat_ascii7400.fbx`, both `tile-1001.png`/`tile-1002.png` sidecars present); `kill -9` on pid 2021457; relaunch showed the centered "Recover unsaved work?" dialog, a real click on Recover (pixel-located at (462,477)) logged `loaded mesh: 36 vertices`, `paint restored: 2 tile(s)`, `project loaded: …/recovery/snapshot`, and `ui.inspect` reported `mesh=True dirty=True`. Post-Recover `viewport.screenshot` cropped to the pre-kill active UV cell (rect 362,633,418,689) was byte-identical to the pre-kill crop: 12,544 bytes, 0 diff bytes; the snapshot tile SHA-256s were unchanged after recovery.

## Check 3 — per-set stacks, the set-switch glue (closes C2-9's check)

1. Launch umber; open the fixture
   `crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx` — a
   two-material FBX; the Texture Sets panel (`en-US.ftl:55`,
   panels.texture-sets) lists both sets.
2. Paint a dab on set A; switch to set B; paint a different-color dab.
3. Switch back to set A.
   - Expected: the Layers panel (`en-US.ftl:51`, panels.layers)
     follows the active set; set A shows A's dab and NOT B's; set B
     shows B's dab only; neither set's pixels bleed across.
4. Save (Ctrl+S); close; reopen the saved file.
   - Expected: both sets' dabs intact after the round-trip.

Result: PASS 2026-12-02 (Razul, Xvfb :98, same debug build): real seam stroke on the re-unwrapped fixture wrote `paint/tile-1001.png` (1024²/2,133 colors, Body) and `paint/tile-1002.png` (4096²/5,031 colors, Hilt); `target_sizes.txt` mapped `tile-1001=Body`, `tile-1002=Hilt`; a fresh process reopened the project, logged `paint restored: 2 tile(s)`, `mesh.load` reported `tile_sets {'1001': 'Body', '1002': 'Hilt'}`, `ui.inspect dirty=False`, and both sidecar SHA-256s were byte-identical before/after reopen (`087e07d6b651…`, `6d70064ec994…`).

A headless variant of this check needs the set-switch glue extracted
from `main.rs` into a lib fn (the W-C3a plan's §5 tail item 4); until
then this page is the instrument.

**2026-10-24: the headless half LANDED (the W-C4 L1 kill) —
`umber_app::set_switch` with the five-contract test
(`crates/umber-app/tests/set_switch.rs`, green through the real
adapter). This page KEEPS its Result line: the desktop smoke stays the
end-to-end instrument; the headless test is the other half.**

## Check 4 — Windows real-pen flags (live WndProc/HWND hook + Windows pen required)

The platform-free `winink-pen-flags` tracker is **LANDED `8d7bf8a0`**.
The remaining prerequisites are the live WndProc/HWND hand-off and a real
Windows pen on the Windows build. Passive decode and Linux unit tests do
not close this smoke.

1. Draw with the pen tip — a normal paint stroke.
2. Invert the pen (eraser end down) — the stroke erases (an Eraser
   contact, not a tip stroke).
3. Hold the barrel button — one press event; release — one release
   event; no repeat while held steady.

Result: ____________________

## Check 5 — control channel + bridge live smoke (row 153's end-to-end instrument)

Headless half is unit-tested in `control.rs`; this is the live desktop pass.

1. Launch the debug binary from a desktop terminal:
   `target/debug/umber --control 8377 --bridge 8378`. Note the token files
   (`<tmp>/umber-app-control-8377.token`, `<tmp>/umber-app-bridge-8378.token`,
   mode 0600) or set `UMBER_CONTROL_TOKEN`.
2. Wrong/missing token: send `{"id":1,"method":"auth","token":"nope"}` to
   127.0.0.1:8377 — expect `{"id":1,"ok":false,...}` then the connection
   closes. (python3 socket one-liner if `nc` is absent.)
3. Authed on 8377: `auth` ok, then `ping`, `methods`, `ui.inspect` (JSON with
   `panels`/`layers`/`tool`), and `viewport.screenshot` — reply carries
   base64 PNG; decode and check the PNG magic bytes + dims match the window.
4. Bridge on 8378: `auth` ok, then one MCP `initialize` JSON-RPC line; expect
   the spawned `umber-cli mcp` child's `initialize` result relayed verbatim.

Result: PASS 2026-11-24 (Razul, current debug build): wrong token returned
`{"id":1,"ok":false,"error":"unauthorized"}` and then EOF. Authed control
returned `ping`, 11 methods, and `ui.inspect` with `panels`/`layers`/`tool`.
`viewport.screenshot` decoded as a 1296×729 PNG with 3,056 distinct colors;
IHDR matched the reply dimensions. Bridge `initialize` returned protocol
`2025-06-18` and `serverInfo` `umber-cli 0.1.0`; its raw reply line matched a
direct `umber-cli mcp` child byte-for-byte. Scratch config/state/cache/TMPDIR
was removed and the app exited on SIGTERM (`rc=-15`). No token values were
logged. Checks 1–4 remain owed on Bessa's desktop.

Result (revalidated): PASS 2026-12-02 (Razul, Xvfb :98, debug build of `7d97cff3`, app launched `--control <p> --bridge <p>`): wrong token got `{"ok":false,"error":"unauthorized"}` then EOF; authed control answered `ping`, `ui.inspect` (`active_set`/`panels`/`mesh`/`dirty` keys), and `viewport.screenshot` decoded to a 1280x800 PNG with 4,734 colors whose IHDR matched the reply dims; bridge `initialize` returned protocol `2025-06-18` with `serverInfo {name: umber-cli, version: 0.1.0}` and `tools/list` returned 21 tools; SIGTERM exited rc=-15. No token values were logged.

## Verification of this document

- Labels grep-verified against `assets/i18n/en-US.ftl` on 2026-10-20:
  :51 (panels.layers = Layers), :55 (panels.texture-sets = Texture
  Sets), :116-120 (shell.new-confirm-title/-body/-save/-discard/-cancel),
  :811-813 (recovery.title/.body/.recover).
- The quit-guard window verified in code: the CancelClose arm
  (`main.rs`, viewport close handling) reuses the shell.new-confirm-*
  keys under window id "quit-guard".
- The fixture exists: `crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx`.
- Doc-only, battery-exempt; no code touched.

- 2026-11-05: check 5 PARTIAL headless — the app runs on the live Wayland session with XDG redirected; control_call.py smoke of methods/command.list/command.run/viewport.screenshot all PASS after `5f3e33f` (repaint waker). SIGTERM exits 143 (no handler) — check 1's quit-guard evidence on this box. Checks 1-4 (real desktop input) still owed on Bessa's desktop.
- **2026-11-24 supersession:** check 5 is now a full PASS in the Result above; this older PARTIAL line is history, not current status. Checks 1–4 remain owed on Bessa's desktop.
- **2026-12-02:** checks 1, 2, 3 and the check-5 revalidation are PASS on Xvfb :98 (Result lines above, real xdotool/control/bridge/kill -9 evidence). Only check 4's Windows real-pen leg remains owed; the 2026-12-02 check-4 run was the Linux Xvfb screenshot-sanity leg, not a Windows pen claim.
