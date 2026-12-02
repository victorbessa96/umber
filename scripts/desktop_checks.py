#!/usr/bin/env python3
"""desktop_checks.py — desktop smoke driver for docs/loop/desktop-checks.md checks 1-4.

Run from a terminal ON THE DESKTOP (needs a real X11/Wayland session and
xdotool):  python3 scripts/desktop_checks.py --binary ./target/debug/umber

Checks (one `CHECK n: PASS/FAIL <evidence>` line each, in order):
  1  quit guard, dirty close — scratch project + unsaved stroke, window
     close via xdotool is intercepted (quit-guard dialog appears in the
     frame diff), Cancel keeps the process alive, then Discard quits and
     project.json bytes are unchanged on disk.
  2  clean SIGTERM — known PID, SIGTERM exits promptly, exit code recorded,
     no crash artifact under the scratch state dir.
  3  keyboard-driven paint stroke — xdotool drag in the viewport dirties
     the doc (ui.inspect), file.save_project writes the paint/ sidecar
     PNGs under the scratch project dir.
  4  screenshot sanity — fixture FBX loaded, --control viewport.screenshot
     PNG parses (magic + IHDR dims) and is not one uniform color.

Isolation: every launch gets a fresh scratch dir with XDG_CONFIG_HOME /
XDG_DATA_HOME / XDG_STATE_HOME / XDG_CACHE_HOME / TMPDIR redirected into
it and a per-run UMBER_CONTROL_TOKEN, on a unique scratch project dir —
nothing touches the real config. Safe to re-run (idempotent); child
processes are reaped in a finally block. Exit code = number of failed
checks.  --dry-run prints the plan and launches nothing.  --keep keeps
the scratch dir for inspection.

Notes: the control-channel JSONL client is inlined below —
scripts/control_call.py exposes only an argparse main(), no reusable
function, so the same wire protocol (auth-first, one JSON per line) is
implemented here directly. The quit-guard dialog is an egui Window inside
the app's own window (id "quit-guard"), so it is detected via the
viewport.screenshot frame diff, not via xdotool window search.
"""

import argparse
import base64
import ctypes
import ctypes.util
import hashlib
import json
import math
import os
import secrets
import shutil
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
FIXTURE = REPO / "crates" / "umber-mesh" / "tests" / "assets" / "cube_2mat_ascii7400.fbx"
DEFAULT_BINARY = REPO / "target" / "debug" / "umber"

# The fixture's two material names double as texture-set names, so the
# re-unwrapped 6x1 strip routes Body -> tile 1001 and Hilt -> tile 1002
# through set_mesh's per-material auto-assignment (see
# scripts/gen-fbx-2mat-cube.py and docs/loop/briefs/2026-12-01-seam-fixture.md).
SET_NAMES = ["Body", "Hilt"]


# --------------------------------------------------------------------------
# control channel client (JSONL, auth-first — same wire protocol as
# scripts/control_call.py, inlined because that file has no library API)
# --------------------------------------------------------------------------

class ControlClient:
    def __init__(self, port, token, timeout=40.0):
        self.sock = socket.create_connection(("127.0.0.1", port), timeout=timeout)
        self.sock.settimeout(timeout)
        self.f = self.sock.makefile("rw", encoding="utf-8", newline="\n")
        self._id = 0
        r = self._rpc("auth", {"token": token})
        if not r.get("ok"):
            raise RuntimeError(f"control auth failed: {r}")

    def _rpc(self, method, params):
        self._id += 1
        self.f.write(json.dumps({"id": self._id, "method": method, "params": params or {}}) + "\n")
        self.f.flush()
        line = self.f.readline()
        if not line:
            raise RuntimeError(f"control connection closed on {method}")
        return json.loads(line)

    def call(self, method, params=None):
        r = self._rpc(method, params)
        if not r.get("ok"):
            raise RuntimeError(f"{method} failed: {r.get('error')}")
        return r.get("result")

    def close(self):
        try:
            self.f.close()
            self.sock.close()
        except OSError:
            pass


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# --------------------------------------------------------------------------
# minimal PNG decode (8-bit, color type 6/2, non-interlaced) — stdlib only
# --------------------------------------------------------------------------

def decode_png(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("bad PNG magic")
    pos, w, h, depth, ctype, idat = 8, 0, 0, 0, 0, b""
    while pos < len(data):
        (ln,) = struct.unpack(">I", data[pos:pos + 4])
        typ = data[pos + 4:pos + 8]
        body = data[pos + 8:pos + 8 + ln]
        if typ == b"IHDR":
            w, h, depth, ctype = struct.unpack(">IIBB", body[:10])
        elif typ == b"IDAT":
            idat += body
        elif typ == b"IEND":
            break
        pos += 12 + ln
    if depth != 8 or ctype not in (2, 6):
        raise ValueError(f"unsupported PNG: depth={depth} ctype={ctype}")
    bpp = 4 if ctype == 6 else 3
    raw = zlib.decompress(idat)
    stride = w * bpp
    out = bytearray()
    prev = bytearray(stride)
    p = 0
    for _y in range(h):
        filt = raw[p]
        p += 1
        row = bytearray(raw[p:p + stride])
        p += stride
        if filt == 1:
            for i in range(bpp, stride):
                row[i] = (row[i] + row[i - bpp]) & 0xFF
        elif filt == 2:
            for i in range(stride):
                row[i] = (row[i] + prev[i]) & 0xFF
        elif filt == 3:
            for i in range(stride):
                a = row[i - bpp] if i >= bpp else 0
                row[i] = (row[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif filt == 4:
            for i in range(stride):
                a = row[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                pp = a + b - c
                pa, pb, pc = abs(pp - a), abs(pp - b), abs(pp - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                row[i] = (row[i] + pr) & 0xFF
        out += row
        prev = row
    return w, h, bpp, bytes(out)


def png_stats(data):
    w, h, bpp, px = decode_png(data)
    colors = {px[i:i + bpp] for i in range(0, len(px), bpp)}
    return w, h, len(colors)


def frame_diff(a, b):
    """Count differing pixels + their bbox between two decoded frames."""
    wa, ha, bppa, pa = a
    wb, hb, bppb, pb = b
    if (wa, ha) != (wb, hb) or bppa != bppb:
        return 10**9, None
    n, x0, y0, x1, y1 = 0, wa, ha, -1, -1
    for y in range(ha):
        ra, rb = pa[y * wa * bppa:(y + 1) * wa * bppa], pb[y * wb * bppb:(y + 1) * wb * bppb]
        for x in range(wa):
            if ra[x * bppa:x * bppa + bppa] != rb[x * bppb:x * bppb + bppb]:
                n += 1
                if x < x0: x0 = x
                if x > x1: x1 = x
                if y < y0: y0 = y
                if y > y1: y1 = y
    return n, (x0, y0, x1, y1) if n else None


def frame_diff_region(a, b, rect):
    """Differing pixels inside an inclusive bbox, for dialog-text presence.

    A dismissed quit dialog can leave small hover/cursor/render deltas elsewhere
    in the frame. Its title/body region is the stable signal: when Cancel really
    dismisses it, that region returns to the pre-dialog frame.
    """
    wa, ha, bppa, pa = a
    wb, hb, bppb, pb = b
    if (wa, ha) != (wb, hb) or bppa != bppb:
        return 10**9
    x0, y0, x1, y1 = rect
    x0, y0 = max(0, x0), max(0, y0)
    x1, y1 = min(wa - 1, x1), min(ha - 1, y1)
    if x1 < x0 or y1 < y0:
        return 0
    n = 0
    for y in range(y0, y1 + 1):
        ra = pa[y * wa * bppa:(y + 1) * wa * bppa]
        rb = pb[y * wb * bppb:(y + 1) * wb * bppb]
        for x in range(x0, x1 + 1):
            if ra[x * bppa:x * bppa + bppa] != rb[x * bppb:x * bppb + bppb]:
                n += 1
    return n


# --------------------------------------------------------------------------
# xdotool + process helpers
# --------------------------------------------------------------------------

def have_xdotool():
    return shutil.which("xdotool") is not None


def xd(*args, timeout=25):
    return subprocess.run(["xdotool", *args], capture_output=True, text=True, timeout=timeout)


def find_umber_window(timeout=90, pid=None):
    deadline = time.time() + timeout
    while time.time() < deadline:
        args = ["search", "--name", "^Umber$"]
        if pid is not None:
            args[1:1] = ["--pid", str(pid)]
        r = xd(*args)
        if r.returncode == 0 and r.stdout.strip():
            return r.stdout.split()[0]
        time.sleep(1.0)
    return None


class _XClientMessageEvent(ctypes.Structure):
    _fields_ = [
        ("type", ctypes.c_int),
        ("serial", ctypes.c_ulong),
        ("send_event", ctypes.c_int),
        ("display", ctypes.c_void_p),
        ("window", ctypes.c_ulong),
        ("message_type", ctypes.c_ulong),
        ("format", ctypes.c_int),
        ("data", ctypes.c_ulong * 5),
    ]


def send_wm_delete(win):
    """Send a real WM_DELETE_WINDOW ClientMessage to `win`.

    `xdotool windowclose` can destroy/kill the X window instead of asking the
    client to close; winit only raises `close_requested` for the protocol
    message, which is exactly the path the C2-1 quit guard must intercept.
    """
    libname = ctypes.util.find_library("X11") or "libX11.so.6"
    x11 = ctypes.CDLL(libname)
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XInternAtom.restype = ctypes.c_ulong
    x11.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
    x11.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int,
                               ctypes.c_long, ctypes.POINTER(_XClientMessageEvent)]
    x11.XFlush.argtypes = [ctypes.c_void_p]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    d = x11.XOpenDisplay(None)
    if not d:
        raise RuntimeError("XOpenDisplay failed; DISPLAY/XAUTHORITY not usable")
    try:
        wm_protocols = x11.XInternAtom(d, b"WM_PROTOCOLS", False)
        wm_delete = x11.XInternAtom(d, b"WM_DELETE_WINDOW", False)
        ev = _XClientMessageEvent()
        ev.type = 33  # ClientMessage
        ev.display = d
        ev.window = int(win)
        ev.message_type = wm_protocols
        ev.format = 32
        ev.data = (ctypes.c_ulong * 5)(wm_delete, 0, 0, 0, 0)
        if not x11.XSendEvent(d, int(win), False, 0, ctypes.byref(ev)):
            raise RuntimeError("XSendEvent(WM_DELETE_WINDOW) failed")
        x11.XFlush(d)
    finally:
        x11.XCloseDisplay(d)


def win_geom(win):
    r = xd("getwindowgeometry", "--shell", win)
    g = {}
    for line in r.stdout.splitlines():
        if "=" in line:
            k, v = line.split("=", 1)
            g[k.strip()] = int(v)
    return g  # X Y WIDTH HEIGHT


def inspected_ppp(ins):
    ppp = float(ins.get("pixels_per_point", 0.0))
    if not math.isfinite(ppp) or ppp <= 0.0:
        raise RuntimeError(f"invalid ui.inspect pixels_per_point: {ppp}")
    return ppp


def physical_origin(ins, fallback_origin=(0.0, 0.0)):
    origin = ins.get("content_origin")
    if origin is None:
        origin = fallback_origin
    if len(origin) != 2:
        raise RuntimeError(f"invalid ui.inspect content_origin: {origin}")
    return float(origin[0]), float(origin[1])


def uv_drag_geometry(ins, fallback_origin=(0.0, 0.0)):
    """Map the active logical UV rect into physical X11 root coordinates."""
    panels = ins.get("panels", [])
    uv = next((p for p in panels if p.get("active") == "UvView"), None)
    if not uv:
        raise RuntimeError(f"no active UvView in ui.inspect: {panels}")
    ppp = inspected_ppp(ins)
    origin = physical_origin(ins, fallback_origin)
    logical = [float(v) for v in uv["rect"]]
    if len(logical) != 4 or logical[2] <= logical[0] or logical[3] <= logical[1]:
        raise RuntimeError(f"invalid UvView rect in ui.inspect: {logical}")
    uv_rect = tuple(
        origin[index % 2] + value * ppp for index, value in enumerate(logical)
    )
    present = (ins.get("uv_view") or {}).get("present_tiles") or []
    if len(present) > 1:
        # Multi-tile UDIM: uv_view's interaction square is the ACTIVE cell,
        # not the whole leaf. Drag inside Body's face-1 island (u .348-.651,
        # v .015-.484); the last point sits on the cross-u=1 seam mirror.
        cell_rect, ppp, origin, _active = active_uv_cell(ins, fallback_origin)
        w, h = cell_rect[2] - cell_rect[0], cell_rect[3] - cell_rect[1]
        local = [(0.45, 0.25), (0.50, 0.30), (0.55, 0.25), (0.60, 0.30), (0.6480417, 0.25)]
        points = [(cell_rect[0] + u * w, cell_rect[3] - v * h) for u, v in local]
        for point in points:
            x, y = point
            if not (cell_rect[0] <= x <= cell_rect[2] and cell_rect[1] <= y <= cell_rect[3]):
                raise RuntimeError(f"multi-tile drag point {point} escapes active UV cell {cell_rect}")
        return points, cell_rect, ppp, origin
    cx, cy = (uv_rect[0] + uv_rect[2]) * 0.5, (uv_rect[1] + uv_rect[3]) * 0.5
    dx, dy = 55.0 * ppp, 45.0 * ppp
    points = [
        (cx - dx * 1.25, cy - dy * 1.25),
        (cx - dx, cy - dy),
        (cx - dx * 0.35, cy + dy * 0.45),
        (cx + dx * 0.35, cy - dy * 0.3),
        (cx + dx, cy + dy),
    ]
    for point in points:
        x, y = point
        if not (uv_rect[0] <= x <= uv_rect[2] and uv_rect[1] <= y <= uv_rect[3]):
            raise RuntimeError(f"drag point {point} escapes transformed UV viewport {uv_rect}")
    return points, uv_rect, ppp, origin


def quit_button_point(ins, frame_size, button, fallback_origin=(0.0, 0.0)):
    """Current-frame center plus measured logical offset, in physical pixels."""
    offsets = {"cancel": (-6.0, 39.0), "discard": (-70.0, 39.0)}
    if button not in offsets:
        raise ValueError(f"unknown quit button: {button}")
    ppp = inspected_ppp(ins)
    origin = physical_origin(ins, fallback_origin)
    offset = offsets[button]
    return (
        origin[0] + frame_size[0] * 0.5 + offset[0] * ppp,
        origin[1] + frame_size[1] * 0.5 + offset[1] * ppp,
    )


def resize_window(win, launch, logical_size=(1100.0, 700.0)):
    """Resize in native physical pixels and wait for a matching fresh frame."""
    ins = launch.inspect()
    native_ppp = float(ins.get("native_pixels_per_point") or inspected_ppp(ins))
    if not math.isfinite(native_ppp) or native_ppp <= 0.0:
        raise RuntimeError(f"invalid native pixels_per_point: {native_ppp}")
    expected = tuple(round(value * native_ppp) for value in logical_size)
    result = xd("windowsize", win, str(expected[0]), str(expected[1]))
    if result.returncode != 0:
        raise RuntimeError(f"xdotool windowsize failed: {result.stderr.strip()}")
    deadline = time.time() + 20
    actual = None
    while time.time() < deadline:
        png, res = launch.screenshot()
        actual = (res.get("width"), res.get("height"))
        if actual == expected:
            return decode_png(png), res
        time.sleep(0.5)
    raise RuntimeError(f"window resize did not reach {expected}; last frame={actual}")


def paint_stroke(win, launch):
    """Plain-primary drag inside the current active UV-view rect."""
    g = win_geom(win)
    ins = launch.inspect()
    if not any(p.get("active") == "UvView" for p in ins.get("panels", [])):
        # Compact/fractional layouts can park 2D UV as an inactive tab beside
        # Viewport. Use the real registry action, then re-read the live rect.
        launch.client.call("command.run", {"id": "view.viewport_preset_2d"})
        time.sleep(1.0)
        ins = launch.inspect()
    points, uv_rect, ppp, origin = uv_drag_geometry(
        ins, fallback_origin=(g["X"], g["Y"])
    )
    for x, y in points:
        if not (g["X"] <= x <= g["X"] + g["WIDTH"]
                and g["Y"] <= y <= g["Y"] + g["HEIGHT"]):
            raise RuntimeError(f"drag point {(x, y)} escapes X11 window {g}")
    cmds = ["mousemove", str(round(points[0][0])), str(round(points[0][1])),
            "mousedown", "1", "sleep", "0.3"]
    for x, y in points[1:]:
        cmds += ["mousemove", str(round(x)), str(round(y)), "sleep", "0.25"]
    cmds += ["mouseup", "1"]
    result = xd(*cmds, timeout=30)
    if result.returncode != 0:
        raise RuntimeError(f"xdotool UV drag failed: {result.stderr.strip()}")
    return (f"UV ppp={ppp:g}, origin={origin}, rect={tuple(round(v, 2) for v in uv_rect)}, "
            f"{len(points)}/{len(points)} drag points inside")


def click_at(fx, fy):
    result = xd("mousemove", str(round(fx)), str(round(fy)),
                "sleep", "0.3", "click", "1", timeout=20)
    if result.returncode != 0:
        raise RuntimeError(f"xdotool click failed: {result.stderr.strip()}")


def make_project(dirpath):
    """Minimal valid v1 .umber project dir (sets named after the fixture's
    materials so mesh-load tile routing lands on them)."""
    dirpath.mkdir(parents=True, exist_ok=True)
    channels = [{"name": "baseColor", "kind": "Color"}]
    doc = {
        "version": 1,
        "texture_sets": [
            {"name": n, "resolution": 1024, "channels": channels, "tiles": {}}
            for n in SET_NAMES
        ],
        "layer_sets": [
            {"texture_set": n, "layer_ids": [], "next_layer_id": 1} for n in SET_NAMES
        ],
        "settings": {"active_texture_set": SET_NAMES[0]},
    }
    (dirpath / "project.json").write_text(json.dumps(doc, indent=2))
    return dirpath / "project.json"


class Launch:
    """One app launch on a unique scratch dir with XDG fully redirected."""

    def __init__(self, binary, scratch, name, control=True, mesh_at_start=False):
        self.run = scratch / name
        self.run.mkdir(parents=True, exist_ok=True)
        xdg = self.run / "xdg"
        self.env = os.environ.copy()
        for key, sub in (("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"),
                         ("XDG_STATE_HOME", "state"), ("XDG_CACHE_HOME", "cache"),
                         ("TMPDIR", "../tmp")):
            p = (xdg / sub) if not sub.startswith("..") else self.run / "tmp"
            p.mkdir(parents=True, exist_ok=True)
            self.env[key] = str(p)
        self.token = secrets.token_hex(24)
        self.env["UMBER_CONTROL_TOKEN"] = self.token
        # Checks 1-4 exercise close/recovery/paint/capture behavior, not the
        # separate first-run Quick Setup flow. Seed only this isolated profile
        # so the centered setup window cannot intercept the smoke's strokes.
        prefs = xdg / "data" / "umber"
        prefs.mkdir(parents=True, exist_ok=True)
        (prefs / "preferences").write_text("nav=painter\n")
        self.port = free_port() if control else None
        args = [str(binary)]
        if mesh_at_start:
            args.append(str(FIXTURE))
        if control:
            args += ["--control", str(self.port)]
        self.log = open(self.run / "app.log", "ab")
        self.proc = subprocess.Popen(args, cwd=REPO, env=self.env,
                                     stdout=self.log, stderr=subprocess.STDOUT,
                                     start_new_session=True)
        self.client = None

    def log_tail(self, n=400):
        try:
            self.log.flush()
            return (self.run / "app.log").read_text(errors="replace")[-n:]
        except OSError:
            return ""

    def wait_control(self, timeout=90):
        deadline = time.time() + timeout
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(f"app exited early rc={self.proc.returncode}; log: {self.log_tail()}")
            try:
                client = ControlClient(self.port, self.token)
                client.call("ping")
                self.client = client
                return client
            except (OSError, RuntimeError):
                time.sleep(1.0)
        raise RuntimeError(f"control channel not ready in {timeout}s; log: {self.log_tail()}")

    def alive(self):
        return self.proc.poll() is None

    def screenshot(self):
        res = self.client.call("viewport.screenshot")
        return base64.b64decode(res["png_base64"]), res

    def inspect(self):
        return self.client.call("ui.inspect")

    def close(self):
        try:
            if self.client:
                self.client.close()
        finally:
            if self.alive():
                try:
                    os.killpg(self.proc.pid, signal.SIGTERM)
                    self.proc.wait(10)
                except (ProcessLookupError, subprocess.TimeoutExpired):
                    try:
                        os.killpg(self.proc.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
            self.log.close()


def wait_dirty(launch, timeout=20):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            if launch.inspect().get("dirty"):
                return True
        except RuntimeError:
            pass
        time.sleep(0.5)
    return False


# --------------------------------------------------------------------------
# the four checks
# --------------------------------------------------------------------------

def coordinate_self_checks():
    """Pure coordinate pins; no app, GPU, display, or external packages."""
    def inspect_fixture(ppp, origin, rect=(40.0, 30.0, 440.0, 530.0)):
        return {
            "pixels_per_point": ppp,
            "native_pixels_per_point": ppp,
            "content_origin": list(origin) if origin is not None else None,
            "panels": [{"active": "UvView", "rect": list(rect)}],
        }

    # Two logical window sizes crossed with native 1x, fractional, and 2x.
    # Every synthesized pointer position must stay in the transformed UV view.
    for width, height in ((1280.0, 800.0), (1100.0, 700.0)):
        for ppp in (1.0, 1.34375, 2.0):
            ins = inspect_fixture(
                ppp, (17.0, 23.0), (40.0, 30.0, width * 0.8, height * 0.75)
            )
            points, uv_rect, _, _ = uv_drag_geometry(ins)
            assert len(points) == 5
            for x, y in points:
                assert uv_rect[0] <= x <= uv_rect[2]
                assert uv_rect[1] <= y <= uv_rect[3]

    points, _, _, _ = uv_drag_geometry(inspect_fixture(1.0, (0.0, 0.0)))
    assert points[0] == (171.25, 223.75)
    points, _, _, _ = uv_drag_geometry(inspect_fixture(1.34375, (11.0, 13.0)))
    assert math.isclose(points[0][0], 241.1171875, abs_tol=1e-9)
    assert math.isclose(points[0][1], 313.6640625, abs_tol=1e-9)

    one_x = inspect_fixture(1.0, (0.0, 0.0))
    assert quit_button_point(one_x, (1280, 800), "cancel") == (634.0, 439.0)
    assert quit_button_point(one_x, (1280, 800), "discard") == (570.0, 439.0)
    fractional = inspect_fixture(1.34375, None)
    assert quit_button_point(
        fractional, (1478, 941), "cancel", fallback_origin=(11.0, 13.0)
    ) == (741.9375, 535.90625)
    assert quit_button_point(
        fractional, (1478, 941), "discard", fallback_origin=(11.0, 13.0)
    ) == (655.9375, 535.90625)
    two_x = inspect_fixture(2.0, (10.0, 20.0))
    assert quit_button_point(two_x, (2200, 1400), "cancel") == (1098.0, 798.0)
    assert quit_button_point(two_x, (2200, 1400), "discard") == (970.0, 798.0)
    return 14


DIALOG_PIX_THRESHOLD = 800  # frame-diff pixels that count as "dialog drawn"


def check1_quit_guard(binary, scratch):
    if not have_xdotool():
        return "FAIL", "xdotool not found on PATH"
    proj_json = make_project(scratch / "c1" / "project")
    launch = Launch(binary, scratch, "c1", control=True)
    try:
        c = launch.wait_control()
        c.call("project.open", {"path": str(proj_json.parent)})
        c.call("mesh.load", {"path": str(FIXTURE)})
        win = find_umber_window(pid=launch.proc.pid)
        if not win:
            return "FAIL", "no 'Umber' window found via xdotool"
        xd("windowactivate", "--sync", win)
        xd("key", "b")  # brush tool
        time.sleep(1)
        paint_stroke(win, launch)
        if not wait_dirty(launch):
            return "FAIL", f"stroke did not dirty the doc; log: {launch.log_tail(200)}"
        base_png, _ = launch.screenshot()
        base = decode_png(base_png)
        hash0 = hashlib.sha256(proj_json.read_bytes()).hexdigest()[:16]
        send_wm_delete(win)
        time.sleep(2.5)
        if not launch.alive():
            return "FAIL", "process exited on window close despite dirty doc (quit guard did not intercept)"
        shot_png, _ = launch.screenshot()
        n, bbox = frame_diff(base, decode_png(shot_png))
        if n < DIALOG_PIX_THRESHOLD or not bbox:
            return "FAIL", f"no quit-guard dialog in frame after close (diff={n}px); alive=True"
        # Dismissal is judged in the dialog's title/body region only. Global
        # diff can stay nonzero from hover/cursor/render deltas after a real
        # Cancel (measured: 1437px at ppp=1.34375 with OCR confirming dismissal).
        dialog_text_rect = (
            bbox[0], bbox[1], bbox[2], bbox[1] + int((bbox[3] - bbox[1]) * 0.6)
        )
        # Measured at 1280x800/ppp=1: frame_center=(640,400),
        # Cancel=(634,439) offset=(-6,+39), Discard=(570,439)
        # offset=(-70,+39). Current ppp and frame size drive both clicks.
        g = win_geom(win)
        ins = launch.inspect()
        cx, cy = quit_button_point(
            ins, (base[0], base[1]), "cancel", fallback_origin=(g["X"], g["Y"])
        )
        cancelled = False
        n2 = n
        for _ in range(3):
            click_at(cx, cy)
            time.sleep(1.2)
            if not launch.alive():
                return "FAIL", "process exited after clicking Cancel (should stay alive)"
            after = decode_png(launch.screenshot()[0])
            n2 = frame_diff_region(base, after, dialog_text_rect)
            if n2 < DIALOG_PIX_THRESHOLD:
                cancelled = True
                break
        if not cancelled:
            return "FAIL", f"Cancel click did not dismiss the dialog text (region diff still {n2}px), process alive"

        # Rebase after a real resize: Discard must use the new frame center,
        # not ratios carried over from the initial window geometry.
        base, resized = resize_window(win, launch)
        send_wm_delete(win)
        time.sleep(2.5)
        if not launch.alive():
            return "FAIL", "process exited on second close (guard should ask again while dirty)"
        shot_png, _ = launch.screenshot()
        n3, bbox = frame_diff(base, decode_png(shot_png))
        if n3 < DIALOG_PIX_THRESHOLD or not bbox:
            return "FAIL", f"dialog did not reappear on second close (diff={n3}px)"
        g = win_geom(win)
        ins = launch.inspect()
        dx, dy = quit_button_point(
            ins, (base[0], base[1]), "discard", fallback_origin=(g["X"], g["Y"])
        )
        clicked_discard = False
        rc = None
        for _ in range(3):
            click_at(dx, dy)
            try:
                rc = launch.proc.wait(15)
                clicked_discard = True
                break
            except subprocess.TimeoutExpired:
                continue
        if not clicked_discard:
            return "FAIL", "Discard click did not quit the app within 15s x3"
        hash1 = hashlib.sha256(proj_json.read_bytes()).hexdigest()[:16]
        if hash1 != hash0:
            return "FAIL", f"project.json changed on disk across dirty-quit ({hash0} -> {hash1})"
        return "PASS", (f"dirty close intercepted (dialog diff={n}px), Cancel kept pid "
                        f"{launch.proc.pid} alive at ({cx:.2f},{cy:.2f}), resized frame "
                        f"{resized.get('width')}x{resized.get('height')}, Discard quit "
                        f"rc={rc} at ({dx:.2f},{dy:.2f}), project.json sha {hash0} unchanged")
    finally:
        launch.close()


def check2_sigterm(binary, scratch):
    launch = Launch(binary, scratch, "c2", control=False, mesh_at_start=True)
    try:
        win = find_umber_window(timeout=90, pid=launch.proc.pid) if have_xdotool() else None
        if not win:
            time.sleep(20)  # no xdotool/window visibility: give GPU startup a beat
        pid = launch.proc.pid
        os.kill(pid, signal.SIGTERM)
        try:
            rc = launch.proc.wait(30)
        except subprocess.TimeoutExpired:
            return "FAIL", f"SIGTERM to pid {pid}: still running after 30s"
        state = launch.run / "xdg" / "state"
        crashes = [p for p in state.rglob("*") if p.is_file() and "crash" in p.name.lower()]
        code = -rc if rc < 0 else rc  # 143 == 128+SIGTERM via shell; python gives -15
        if crashes:
            return "FAIL", f"SIGTERM pid={pid} exit={code} but crash artifacts written: {crashes}"
        return "PASS", (f"SIGTERM pid={pid} -> clean exit code {code} "
                        f"(143 = no SIGTERM handler, per the 2026-11-05 note) within 30s, "
                        f"0 crash artifacts under scratch state dir, window={'found' if win else 'n/a'}")
    finally:
        launch.close()


def check3_keyboard_stroke_sidecar(binary, scratch):
    if not have_xdotool():
        return "FAIL", "xdotool not found on PATH"
    proj_json = make_project(scratch / "c3" / "project")
    launch = Launch(binary, scratch, "c3", control=True)
    try:
        c = launch.wait_control()
        c.call("project.open", {"path": str(proj_json.parent)})
        c.call("mesh.load", {"path": str(FIXTURE)})
        win = find_umber_window(pid=launch.proc.pid)
        if not win:
            return "FAIL", "no 'Umber' window found via xdotool"
        xd("windowactivate", "--sync", win)
        xd("key", "b")
        time.sleep(1)
        _, resized = resize_window(win, launch)
        stroke_info = paint_stroke(win, launch)
        if not wait_dirty(launch):
            return "FAIL", f"xdotool stroke did not set dirty; log: {launch.log_tail(200)}"
        c.call("command.run", {"id": "file.save_project"})
        sidecars = []
        deadline = time.time() + 20
        while time.time() < deadline and not sidecars:
            sidecars = sorted((proj_json.parent / "paint").rglob("*.png"))
            if not sidecars:
                time.sleep(0.5)
        if not sidecars:
            return "FAIL", f"dirty=True after stroke but no paint/ sidecar PNG after save; log: {launch.log_tail(200)}"
        names = ", ".join(str(p.relative_to(proj_json.parent)) for p in sidecars)
        return "PASS", (f"xdotool stroke -> ui.inspect dirty=True; file.save_project wrote "
                        f"sidecar(s): {names}; resized={resized.get('width')}x"
                        f"{resized.get('height')}, {stroke_info}")
    finally:
        launch.close()


def check4_screenshot_sanity(binary, scratch):
    launch = Launch(binary, scratch, "c4", control=True, mesh_at_start=True)
    try:
        c = launch.wait_control()
        deadline = time.time() + 60
        mesh = None
        while time.time() < deadline:
            ins = c.call("ui.inspect")
            mesh = ins.get("mesh")
            if mesh:
                break
            time.sleep(1.0)
        if not mesh:
            return "FAIL", f"fixture mesh not loaded at startup; log: {launch.log_tail(200)}"
        time.sleep(3)  # let a few frames paint
        png, res = launch.screenshot()
        if png[:8] != b"\x89PNG\r\n\x1a\n":
            return "FAIL", "viewport.screenshot payload is not a PNG"
        w, h, ncolors = png_stats(png)
        if (w, h) != (res.get("width"), res.get("height")):
            return "FAIL", f"PNG IHDR {w}x{h} != reply dims {res.get('width')}x{res.get('height')}"
        if ncolors <= 1:
            return "FAIL", f"screenshot is one uniform color ({w}x{h}, 1 color)"
        return "PASS", (f"viewport.screenshot PNG ok: {w}x{h}, magic valid, dims match reply, "
                        f"{ncolors} distinct colors, mesh={mesh}")
    finally:
        launch.close()


def active_uv_cell(ins, fallback_origin=(0.0, 0.0)):
    """Physical X11 rect of the active UDIM cell inside the active UvView leaf.

    Multi-tile UV mode draws the full 10x10 grid in the largest centered
    square of the leaf; the active tile is one cell (uv_view.rs). The leaf
    rect from ui.inspect is logical points, so it scales by the effective
    ppp and shifts by content_origin exactly like the other probes.
    """
    panels = ins.get("panels", [])
    uv = next((p for p in panels if p.get("active") == "UvView"), None)
    if not uv:
        raise RuntimeError(f"no active UvView in ui.inspect: {panels}")
    ppp = inspected_ppp(ins)
    origin = physical_origin(ins, fallback_origin)
    logical = [float(v) for v in uv["rect"]]
    logical[3] -= 24.0  # FOOTER_H: the UV canvas sits above the footer strip
    w, h = logical[2] - logical[0], logical[3] - logical[1]
    s = min(w, h) / 10.0
    ox = logical[0] + (w - s * 10.0) / 2.0
    oy = logical[1] + (h - s * 10.0) / 2.0
    active = int((ins.get("uv_view") or {}).get("active_tile", 1001))
    col, row = (active - 1001) % 10, (active - 1001) // 10
    left, top = ox + col * s, oy + (10 - 1 - row) * s
    rect = tuple(origin[i % 2] + v * ppp for i, v in enumerate((left, top, left + s, top + s)))
    return rect, ppp, origin, active


def seam_stroke(win, launch):
    """Real xdotool drag at the pinned Body-side UV of the cross-u=1 seam.

    Uses the same transformed active-UvView rect as `paint_stroke` (the whole
    leaf), but places the drag at local UV (0.55 -> 0.6410417, v=0.25): the
    load_handoff test pins that 0.6410417 mirrors to 1.025625 in tile 1002.
    """
    g = win_geom(win)
    ins = launch.inspect()
    if not any(p.get("active") == "UvView" for p in ins.get("panels", [])):
        launch.client.call("command.run", {"id": "view.viewport_preset_2d"})
        time.sleep(1.0)
        ins = launch.inspect()
    _, uv_rect, ppp, origin = uv_drag_geometry(ins, fallback_origin=(g["X"], g["Y"]))
    active = int((ins.get("uv_view") or {}).get("active_tile", 1001))
    # begin_stroke arms seam mirroring only when the stroke STARTS inside the
    # mirror gate. Start on the pinned near-seam point (4K gate ~0.0088 UV),
    # then wiggle inside Body's face-1 island without leaving the gate.
    local = [(0.6480417, 0.25), (0.45, 0.25), (0.50, 0.30), (0.6480417, 0.25)]
    points = [
        (uv_rect[0] + u * (uv_rect[2] - uv_rect[0]),
         uv_rect[3] - v * (uv_rect[3] - uv_rect[1]))
        for u, v in local
    ]
    for x, y in points:
        if not (uv_rect[0] <= x <= uv_rect[2] and uv_rect[1] <= y <= uv_rect[3]):
            raise RuntimeError(f"seam point {(x, y)} escapes transformed UV viewport {uv_rect}")
        if not (g["X"] <= x <= g["X"] + g["WIDTH"] and g["Y"] <= y <= g["Y"] + g["HEIGHT"]):
            raise RuntimeError(f"seam point {(x, y)} escapes X11 window {g}")
    cmds = ["mousemove", str(round(points[0][0])), str(round(points[0][1])),
            "mousedown", "1", "sleep", "0.3"]
    for x, y in points[1:]:
        cmds += ["mousemove", str(round(x)), str(round(y)), "sleep", "0.25"]
    cmds += ["mouseup", "1"]
    result = xd(*cmds, timeout=30)
    if result.returncode != 0:
        raise RuntimeError(f"xdotool seam drag failed: {result.stderr.strip()}")
    return (f"seam UV tile={active} drag ends at local u=0.6480417 v=0.25 (mirror in 1002), ppp={ppp:g}, "
            f"uv_rect={tuple(round(v, 2) for v in uv_rect)}, {len(points)}/{len(points)} drag points inside")


def check_seam_crossing_stroke(binary, scratch):
    """Real-UI proof: mesh.load wires set_mesh, and a seam-side stroke saves
    both paint/tile-1001.png and paint/tile-1002.png."""
    if not have_xdotool():
        return "FAIL", "xdotool not found on PATH"
    proj_json = make_project(scratch / "seam" / "project")
    # Keep the ACTIVE/Body paint target at the fixture's declared 1024px.
    # A fresh app's default 4K target makes the seam-mirror gate (~0.0088 UV)
    # smaller than one X11 pixel in the UV cell; 1024 keeps the real-UI
    # stroke inside it. Hilt is first registered by material assignment and
    # defaults to 4096; the mixed per-set sizes are intentional and persist.
    (proj_json.parent / "paint").mkdir(parents=True, exist_ok=True)
    (proj_json.parent / "paint" / "target_size.txt").write_text("1024x1024\n")
    launch = Launch(binary, scratch, "seam", control=True)
    try:
        c = launch.wait_control()
        c.call("project.open", {"path": str(proj_json.parent)})
        loaded = c.call("mesh.load", {"path": str(FIXTURE)})
        paint = loaded.get("paint") or {}
        if not (paint.get("seam_graph") and paint.get("multi_tile")):
            return "FAIL", f"mesh.load did not wire set_mesh: {paint}"
        tile_sets = {str(k): v for k, v in (paint.get("tile_sets") or {}).items()}
        if tile_sets != {"1001": "Body", "1002": "Hilt"}:
            return "FAIL", f"tile_sets wrong after mesh.load: {tile_sets}"
        win = find_umber_window(pid=launch.proc.pid)
        if not win:
            return "FAIL", "no 'Umber' window found via xdotool"
        xd("windowactivate", "--sync", win)
        xd("key", "b")
        time.sleep(1)
        stroke_info = seam_stroke(win, launch)
        if not wait_dirty(launch):
            return "FAIL", f"seam stroke did not dirty the doc; log: {launch.log_tail(200)}"
        c.call("command.run", {"id": "file.save_project"})
        wanted = {1001: proj_json.parent / "paint" / "tile-1001.png",
                  1002: proj_json.parent / "paint" / "tile-1002.png"}
        deadline = time.time() + 20
        while time.time() < deadline and not all(p.is_file() for p in wanted.values()):
            time.sleep(0.5)
        missing = [t for t, p in wanted.items() if not p.is_file()]
        if missing:
            found = sorted(str(p.relative_to(proj_json.parent)) for p in (proj_json.parent / "paint").rglob("*.png"))
            return "FAIL", f"seam stroke saved only {found}; missing tiles {missing}; log: {launch.log_tail(200)}"
        stats = {}
        for t, p in wanted.items():
            w, h, ncolors = png_stats(p.read_bytes())
            if ncolors <= 1:
                return "FAIL", f"tile {t} sidecar is uniform ({w}x{h}, 1 color)"
            stats[t] = f"{w}x{h}/{ncolors} colors"
        return "PASS", (f"mesh.load paint={paint}; seam stroke -> dirty=True; save wrote "
                        f"tile-1001 ({stats[1001]}) and tile-1002 ({stats[1002]}); {stroke_info}")
    finally:
        launch.close()


CHECKS = [
    ("1 quit-guard dirty close (xdotool close -> Cancel -> Discard)", check1_quit_guard),
    ("2 clean SIGTERM (known PID, exit code recorded)", check2_sigterm),
    ("3 keyboard stroke -> paint/ sidecar under scratch project", check3_keyboard_stroke_sidecar),
    ("4 viewport.screenshot PNG sanity on fixture FBX", check4_screenshot_sanity),
]


def plan_lines(binary):
    return [f"CHECK {i+1} [dry-run] would run: {name} (binary={binary}, fixture={FIXTURE})"
            for i, (name, _) in enumerate(CHECKS)]


def main():
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--binary", default=str(DEFAULT_BINARY),
                    help="path to the umber binary (default: %(default)s)")
    ap.add_argument("--dry-run", action="store_true",
                    help="print the plan for checks 1-4 and launch nothing")
    ap.add_argument("--seam-check", action="store_true",
                    help="run only the real-UI seam-crossing stroke check (writes tile-1001+tile-1002)")
    ap.add_argument("--coordinate-self-check", action="store_true",
                    help="run pure UV/quit coordinate regression checks")
    ap.add_argument("--scratch-root", "--scratch", default=None,
                    help="parent dir for the per-run scratch dir (default: mkdtemp)")
    ap.add_argument("--keep", action="store_true", help="keep the scratch dir after the run")
    args = ap.parse_args()

    if args.coordinate_self_check:
        count = coordinate_self_checks()
        print(f"COORDINATE SELF-CHECK: PASS {count} cases")
        return 0

    binary = Path(args.binary)
    if args.seam_check:
        if not binary.is_file():
            print(f"CHECK SEAM: FAIL binary not found: {binary}")
            return 4
        if not FIXTURE.is_file():
            print(f"CHECK SEAM: FAIL fixture not found: {FIXTURE}")
            return 4
        if args.scratch_root:
            scratch = Path(args.scratch_root)
            scratch.mkdir(parents=True, exist_ok=True)
            scratch = Path(tempfile.mkdtemp(prefix="seam-", dir=scratch))
        else:
            scratch = Path(tempfile.mkdtemp(prefix="umber-seam-"))
        print(f"# seam scratch: {scratch}  binary: {binary}")
        try:
            try:
                status, evidence = check_seam_crossing_stroke(binary, scratch)
            except Exception as e:  # a check that throws is a FAIL, not a crash
                status, evidence = "FAIL", f"exception: {type(e).__name__}: {e}"
            print(f"CHECK SEAM: {status} {evidence}", flush=True)
            return 0 if status == "PASS" else 1
        finally:
            if args.keep:
                print(f"# scratch kept: {scratch}")
            else:
                shutil.rmtree(scratch, ignore_errors=True)
    if args.dry_run:
        for line in plan_lines(binary):
            print(line)
        print("DRY-RUN: no processes launched, no scratch dir created.")
        return 0

    if not binary.is_file():
        print(f"CHECK 1..4: FAIL binary not found: {binary}")
        return 4
    if not FIXTURE.is_file():
        print(f"CHECK 1..4: FAIL fixture not found: {FIXTURE}")
        return 4

    if args.scratch_root:
        scratch = Path(args.scratch_root)
        scratch.mkdir(parents=True, exist_ok=True)
        scratch = Path(tempfile.mkdtemp(prefix="dchecks-", dir=scratch))
    else:
        scratch = Path(tempfile.mkdtemp(prefix="umber-dchecks-"))
    print(f"# scratch: {scratch}  binary: {binary}")

    failures = 0
    try:
        for i, (name, fn) in enumerate(CHECKS, start=1):
            try:
                status, evidence = fn(binary, scratch)
            except Exception as e:  # a check that throws is a FAIL, not a crash
                status, evidence = "FAIL", f"exception: {type(e).__name__}: {e}"
            print(f"CHECK {i}: {status} {evidence}", flush=True)
            if status != "PASS":
                failures += 1
    finally:
        if args.keep:
            print(f"# scratch kept: {scratch}")
        else:
            shutil.rmtree(scratch, ignore_errors=True)
    return failures


if __name__ == "__main__":
    sys.exit(main())
