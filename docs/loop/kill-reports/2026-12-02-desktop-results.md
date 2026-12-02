# Desktop results — 2026-12-02 (Xvfb real-UI pass)

Scope: the owed desktop-check smokes on the current debug build, executed for real under Xvfb (no kittest substitution): quit-guard dirty close, clean SIGTERM, keyboard stroke sidecar, screenshot sanity, kill -9 autosave recovery with a Recover pixel comparison, per-set Body/Hilt save/reopen, and a check-5 control+bridge revalidation.

Environment: minihost, Xvfb `:98` 1280x800x24, Mesa llvmpipe (software), `target/debug/umber` built from code commit `4cbf8667` (origin `7d97cff3` after the docs row), XDG fully redirected into scratch, per-run `UMBER_CONTROL_TOKEN`. Commands and scratch: `python3 scripts/desktop_checks.py --binary target/debug/umber …`, plus throwaway probes under `~/.hermes/cache/scratch/umber-desktop-extra2` and `umber-recovery` (removed after the run; no repo bytes touched).

## Results at this tree

- Check 1 (quit guard): PASS. `desktop_checks.py` check 1 — dirty close intercepted (frame diff 89,955 px), real Cancel click kept pid 2051839 alive at (631.94,452.41), window resized to 1478x941, Discard click quit rc=0 at (644.94,522.91), `project.json` SHA `d6ec27a2ae88a172…` unchanged on disk.
- Check 2 (clean SIGTERM): PASS. pid 2051939 exited code 15 (143 = no SIGTERM handler) within 30 s, 0 crash artifacts under the scratch state dir.
- Check 3 (keyboard stroke sidecar): PASS. xdotool stroke set `ui.inspect dirty=True`; `file.save_project` wrote `paint/tile-1001.png`; resized frame 1478x941 at UV ppp=1.34375 with all 5 drag points inside the transformed UV rect.
- Check 4 (screenshot sanity, Linux leg): PASS. `viewport.screenshot` PNG magic valid, 1280x800 IHDR == reply dims, 4,582 distinct colors, mesh loaded. This is NOT the Windows real-pen leg; that stays owed.
- Check 2-C2-3 (kill -9 recovery): PASS. Real seam stroke dirtied the doc; the 120 s autosave wrote `<XDG_DATA_HOME>/umber/recovery/snapshot` with `recovery.txt` (project + mesh) and both tile sidecars. `kill -9` pid 2021457. Relaunch showed the centered "Recover unsaved work?" dialog; a real xdotool click on Recover (462,477) logged `loaded mesh: 36 vertices`, `paint restored: 2 tile(s)`, `project loaded: …/recovery/snapshot`; `ui.inspect` then reported `mesh=True`, `dirty=True`. Pixel comparison: post-Recover screenshot cropped to the pre-kill active UV cell rect (362,633,418,689) was byte-identical to the pre-kill crop (12,544 bytes, 0 diff bytes); snapshot tile SHA-256s unchanged after recovery (`tile-1001` `0c71a4c4…`, `tile-1002` `eb3526c2…`); SIGTERM then exited cleanly.
- Per-set Body/Hilt save/reopen (check 3 round-trip): PASS. Seam stroke saved `tile-1001` 1024x1024/2,133 colors (Body) and `tile-1002` 4096x4096/5,031 colors (Hilt); `target_sizes.txt` mapped `tile-1001=Body`, `tile-1002=Hilt`. A fresh process reopened, logged `paint restored: 2 tile(s)`, `mesh.load` reported `tile_sets {'1001':'Body','1002':'Hilt'}`, `dirty=False`, and both sidecar SHA-256s were unchanged (`087e07d6b651…`, `6d70064ec994…`).
- Check 5 revalidation (control + bridge): PASS. App launched `--control <p> --bridge <p>`: wrong token → `{"ok":false,"error":"unauthorized"}` then EOF; authed control answered `ping`, `ui.inspect`, and `viewport.screenshot` (1280x800 PNG, 4,734 colors, IHDR == reply dims); bridge `initialize` → protocol `2025-06-18`, `serverInfo umber-cli 0.1.0`, `tools/list` → 21 tools; SIGTERM rc=-15. No token values logged.

## Boundary

Linux Xvfb + llvmpipe evidence only. It does not claim physical KWin/Xwayland synthetic pointer delivery, a Windows pen, or the Windows build. Check 4's real-pen leg remains owed on Windows. The PR/origin gate is separate: safe-push + `git ls-remote origin master`.
