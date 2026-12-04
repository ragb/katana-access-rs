r"""Hardware probe for the BOSS KATANA MkII.

Throwaway exploration code: not shipped. Findings go to docs/sysex-notes.md,
raw dumps to katana-core/tests/fixtures/. The block map comes from
katana_map.json, generated with the Rust tables by tools/gen/gen_map.py.

    .venv\Scripts\python.exe katanaprobe.py ports
    .venv\Scripts\python.exe katanaprobe.py read             # identity, areas, fixtures (questions 1, 2, 5)
    .venv\Scripts\python.exe katanaprobe.py listen 120       # log what the amp pushes (questions 3, 4)
    .venv\Scripts\python.exe katanaprobe.py rq1 60000010 16  # one read
    .venv\Scripts\python.exe katanaprobe.py revtest          # one harmless write to the temporary patch
    .venv\Scripts\python.exe katanaprobe.py colourtest       # reverb colour: write, type, button press (Q8)

BOSS TONE STUDIO must be closed: only one program can open the port. Set
KATANA_PORT to a port-name substring if the port is not called "KATANA".

Safety:
- Reads (RQ1) only, plus editor communication mode (7F 00 00 01), which is
  switched off again on exit, on errors and on Ctrl+C.
- `revtest` is the only other write: it lowers the temporary patch's reverb
  effect level by one step (never raises a level), reads it back, then
  restores the original byte and verifies it.
- Every other 7F address, and anything outside the temporary patch, is
  refused by `dt1()`.
"""

from __future__ import annotations

import json
import os
import sys
import time
from datetime import datetime
from pathlib import Path

import mido

mido.set_backend("mido.backends.rtmidi")

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIXTURES = ROOT / "katana-core" / "tests" / "fixtures"
LOGS = HERE / "logs"
MAP = json.loads((HERE / "katana_map.json").read_text(encoding="utf-8"))

ROLAND = 0x41
MODEL = [0x00, 0x00, 0x00, 0x33]
RQ1, DT1 = 0x11, 0x12

COMM_LEVEL = 0x7F000000
COMM_MODE = 0x7F000001
TEMPORARY = 0x60000000
CURRENT_CHANNEL = 0x00010000
USER_PATCH = 0x10000000
REVERB_BUTTON = 0x7F010105
SLOTS = ["PANEL", "A1", "A2", "A3", "A4", "B1", "B2", "B3", "B4"]


def pack(a: int) -> int:
    return ((a >> 3) & 0x0FE00000) | ((a >> 2) & 0x001FC000) | ((a >> 1) & 0x3F80) | (a & 0x7F)


def unpack(v: int) -> int:
    return ((v & 0x0FE00000) << 3) | ((v & 0x001FC000) << 2) | ((v & 0x3F80) << 1) | (v & 0x7F)


def add(a: int, b: int) -> int:
    """Wire address `a` plus wire-form offset `b`."""
    return unpack(pack(a) + pack(b))


def addn(a: int, n: int) -> int:
    """Wire address `a` plus `n` bytes."""
    return unpack(pack(a) + n)


def b4(v: int) -> list[int]:
    return [(v >> 24) & 0x7F, (v >> 16) & 0x7F, (v >> 8) & 0x7F, v & 0x7F]


def hexs(d) -> str:
    return " ".join(f"{b:02X}" for b in d)


def blocks(area: str):
    return [(int(b["addr"], 16), b["len"], b["name"]) for b in MAP["areas"][area]["blocks"]]


def slot_base(i: int) -> int:
    return unpack(pack(USER_PATCH) + i * pack(0x00010000))


def value(p, raw):
    enc = p["enc"]
    if enc == "TEXT":
        return repr(bytes(raw).decode("ascii", "replace").rstrip())
    if enc == "I7":
        v = raw[0]
    elif enc == "I14":
        v = (raw[0] << 7) | raw[1]
    else:
        v = 0
        for x in raw:
            v = (v << 4) | (x & 0x0F)
    v -= p["ofs"]
    name = MAP["catalogs"].get(p["catalog"] or "", {}).get(str(v))
    return f"{v} ({name})" if name else str(v)


def describe(addr: int, data: list[int]) -> str:
    """Name every known parameter a DT1 covers."""
    hi = addr >> 24
    if hi == 0x60:
        area, base, prefix = "patch", TEMPORARY, ""
    elif hi == 0x10 and ((addr >> 16) & 0x7F) < 9:
        area, base = "patch", slot_base((addr >> 16) & 0x7F)
        prefix = f"[{SLOTS[(addr >> 16) & 0x7F]}] "
    elif addr >> 16 == 0x0001:
        area, base, prefix = "setup", 0, ""
    elif hi == 0x00:
        area, base, prefix = "system", 0, ""
    else:
        return "(command / unknown area)"
    a = pack(addr)
    bl = MAP["areas"][area]["blocks"]
    out = []
    for p in MAP["areas"][area]["params"]:
        pa = pack(add(base, int(bl[p["block"]]["addr"], 16))) + p["off"]
        if a <= pa and pa + p["n"] <= a + len(data):
            out.append(f"{p['path']}={value(p, data[pa - a:pa - a + p['n']])}")
    return prefix + (", ".join(out) if out else "(no known parameter)")


class Amp:
    def __init__(self, log):
        want = os.environ.get("KATANA_PORT", "KATANA").upper()
        ins = [n for n in mido.get_input_names() if want in n.upper()]
        outs = [n for n in mido.get_output_names() if want in n.upper()]
        if not ins or not outs:
            sys.exit(f"no port matching {want!r}. Inputs {mido.get_input_names()}, "
                     f"outputs {mido.get_output_names()}. Is BOSS TONE STUDIO closed?")
        self.inp = mido.open_input(ins[0])
        self.out = mido.open_output(outs[0])
        self.dev = 0x00  # verified: the amp ignores 10; identity() adopts its ID
        self.log = log
        self.editor_mode = False
        log(f"ports in={ins[0]!r} out={outs[0]!r}")

    def close(self):
        try:
            if self.editor_mode:
                self.send(self.frame(DT1, COMM_MODE, [0]))
                time.sleep(0.3)
                self.editor_mode = False
                self.log("editor mode OFF")
        finally:
            self.inp.close()
            self.out.close()

    def send(self, data: list[int]):
        self.out.send(mido.Message("sysex", data=data))
        # BTS waits 20 ms between messages (product_setting.js `interval`).
        time.sleep(0.02)

    def frame(self, cmd, addr, body):
        a = b4(addr)
        ck = (128 - (sum(a) + sum(body)) % 128) & 0x7F
        return [ROLAND, self.dev, *MODEL, cmd, *a, *body, ck]

    def rq1(self, addr: int, size: int):
        self.send(self.frame(RQ1, addr, b4(unpack(size))))

    def dt1(self, addr: int, data: list[int]):
        """Only editor mode and the temporary patch are writable here."""
        in_temp = TEMPORARY <= addr and pack(addr) + len(data) <= pack(TEMPORARY) + 0x1000
        channel = addr == CURRENT_CHANNEL and len(data) == 2 and data[0] == 0 and data[1] < 9
        # The REVERB colour button, as BTS presses it (user approved, Q8).
        reverb_button = addr == REVERB_BUTTON and data == [0]
        if addr != COMM_MODE and not in_temp and not channel and not reverb_button:
            raise RuntimeError(f"refusing to write {addr:08X}")
        self.send(self.frame(DT1, addr, data))

    def drain(self, quiet_ms=300, max_ms=8000) -> list[list[int]]:
        """Collect inbound sysex until the line is quiet."""
        got = []
        start = last = time.monotonic()
        while True:
            msg = self.inp.poll()
            now = time.monotonic()
            if msg is None:
                if now - last > quiet_ms / 1000 or now - start > max_ms / 1000:
                    return got
                time.sleep(0.002)
                continue
            if msg.type in ("clock", "active_sensing"):
                continue
            last = now
            if msg.type == "sysex":
                got.append(list(msg.data))
            else:
                self.log(f"non-sysex: {msg}")

    @staticmethod
    def parse_dt1(d):
        if len(d) >= 12 and d[0] == ROLAND and d[2:6] == MODEL and d[6] == DT1:
            a = (d[7] << 24) | (d[8] << 16) | (d[9] << 8) | d[10]
            return a, d[11:-1]
        return None

    def read(self, addr: int, size: int, quiet_ms=300) -> tuple[list[list[int]], bytes]:
        """RQ1 and return (raw frames, reassembled data from `addr`)."""
        self.rq1(addr, size)
        frames = self.drain(quiet_ms)
        data = bytearray()
        want = pack(addr)
        for f in frames:
            p = self.parse_dt1(f)
            if p and pack(p[0]) == want:
                data += bytes(p[1])
                want += len(p[1])
        return frames, bytes(data)

    def identity(self):
        self.send([0x7E, 0x7F, 0x06, 0x01])
        for f in self.drain(500):
            if f[0] == 0x7E and f[2:4] == [0x06, 0x02]:
                self.dev = f[1]
                return f
        return None

    def editor_on(self):
        _, level = self.read(COMM_LEVEL, 1)
        self.log(f"communication level: {hexs(level)} (BTS for MkII expects 08)")
        self.editor_mode = True  # set first: close() must switch it off even if the send fails
        self.dt1(COMM_MODE, [1])
        self.log("editor mode ON")


def logger(path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    fh = path.open("a", encoding="utf-8")

    def log(line: str):
        stamp = datetime.now().strftime("%H:%M:%S.%f")[:-3]
        fh.write(f"{stamp} {line}\n")
        fh.flush()
        print(stamp, line, flush=True)

    return log


def syx(frames: list[list[int]]) -> bytes:
    return b"".join(bytes([0xF0, *f, 0xF7]) for f in frames)


def read_blocks(a: Amp, area: str, base=0):
    """One RQ1 per block (split at 128 bytes, as BTS does)."""
    frames, total = [], 0
    for off, n, name in blocks(area):
        addr = add(base, off)
        got = 0
        while got < n:
            k = min(128, n - got)
            f, d = a.read(addn(addr, got), k)
            frames += f
            if len(d) != k:
                a.log(f"  block {name} {addr:08X}+{got}: asked {k} bytes, got {len(d)} in {len(f)} frame(s): "
                      + "; ".join(f"{a.parse_dt1(x)[0]:08X}+{len(a.parse_dt1(x)[1])}" for x in f if a.parse_dt1(x)))
            got += k
            total += len(d)
    return frames, total


def cmd_read():
    log = logger(LOGS / f"read-{datetime.now():%Y%m%d-%H%M%S}.log")
    a = Amp(log)
    try:
        reply = a.identity()
        log(f"Q1 identity reply: {hexs([0xF0, *reply, 0xF7]) if reply else 'NONE'}")
        if reply:
            log(f"   family {hexs(reply[5:7])}, family number {hexs(reply[7:9])}, revision {hexs(reply[9:13])}")

        f, d = a.read(0x00010000, 2)
        log(f"RQ1 current channel BEFORE editor mode: {len(f)} frame(s), data {hexs(d)}")

        a.editor_on()
        FIXTURES.mkdir(parents=True, exist_ok=True)

        f, d = a.read(0x00010000, 2)
        (FIXTURES / "setup.syx").write_bytes(syx(f))
        log(f"setup: {hexs(d)} -> {describe(0x00010000, list(d))}")

        f, n = read_blocks(a, "system")
        (FIXTURES / "system.syx").write_bytes(syx(f))
        log(f"system: {len(f)} frames, {n} bytes")

        f, n = read_blocks(a, "patch", TEMPORARY)
        (FIXTURES / "temporary.syx").write_bytes(syx(f))
        log(f"temporary patch: {len(f)} frames, {n} bytes")
        for fr in f:
            pr = a.parse_dt1(fr)
            if pr:
                log(f"  {pr[0]:08X}+{len(pr[1])}: {describe(*pr)[:400]}")

        for i, s in enumerate(SLOTS):
            base = slot_base(i)
            f, n = read_blocks(a, "patch", base)
            (FIXTURES / f"patch-{s.lower()}.syx").write_bytes(syx(f))
            name = next((bytes(d).decode("ascii", "replace") for x in f
                         if (p := a.parse_dt1(x)) and (d := p[1]) and p[0] == base), "?")
            log(f"patch {s:5} @ {base:08X}: {len(f)} frames, {n} bytes, name {name!r}")

        # Status (read-only): amp-in slave mode, GA-FC type.
        f, d = a.read(0x7F010201, 2)
        log(f"status 7F 01 02 01: {len(f)} frame(s), data {hexs(d)}")

        # Q2: how is an oversized request answered?
        f, d = a.read(TEMPORARY, 0x0F48, quiet_ms=800)
        log(f"Q2 whole-patch RQ1 (60000000, size 0x0F48): {len(f)} frame(s), {len(d)} contiguous bytes: "
            + "; ".join(f"{a.parse_dt1(x)[0]:08X}+{len(a.parse_dt1(x)[1])}" for x in f if a.parse_dt1(x)))
        f, d = a.read(0x00000000, 0x40, quiet_ms=600)
        log(f"Q2 RQ1 across system blocks (00000000, 64 bytes): {len(f)} frame(s): "
            + "; ".join(f"{a.parse_dt1(x)[0]:08X}+{len(a.parse_dt1(x)[1])}" for x in f if a.parse_dt1(x)))
        f, d = a.read(add(TEMPORARY, 0x100), 225, quiet_ms=600)
        log(f"Q2 one 225-byte RQ1 (MOD block): {len(f)} frame(s): "
            + "; ".join(f"{a.parse_dt1(x)[0]:08X}+{len(a.parse_dt1(x)[1])}" for x in f if a.parse_dt1(x)))
    finally:
        a.close()


def cmd_listen(seconds: int):
    log = logger(LOGS / f"listen-{datetime.now():%Y%m%d-%H%M%S}.log")
    a = Amp(log)
    try:
        reply = a.identity()
        log(f"identity: {hexs(reply or [])}")
        a.editor_on()
        log(f"listening {seconds} s: turn knobs, press buttons, change channels (panel and GA-FC)")
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            msg = a.inp.poll()
            if msg is None:
                time.sleep(0.003)
                continue
            if msg.type in ("clock", "active_sensing"):
                continue
            if msg.type == "sysex":
                d = list(msg.data)
                pr = a.parse_dt1(d)
                if pr:
                    log(f"DT1 {pr[0]:08X} [{hexs(pr[1])}] {describe(*pr)[:400]}")
                else:
                    log(f"SYSEX {hexs(d)}")
            else:
                log(f"MIDI {msg}")
        log("done")
    finally:
        a.close()


def cmd_rq1(addr: str, size: str):
    log = logger(LOGS / "rq1.log")
    a = Amp(log)
    try:
        a.identity()
        a.editor_on()
        f, d = a.read(int(addr, 16), int(size))
        for x in f:
            log(hexs(x))
        log(f"data: {hexs(d)}")
        log(describe(int(addr, 16), list(d)))
    finally:
        a.close()


def cmd_devtest():
    """Which device IDs does the amp answer RQ1s on? (reads only)"""
    log = logger(LOGS / "devtest.log")
    a = Amp(log)
    try:
        reply = a.identity()
        log(f"identity: {hexs(reply or [])}; adopted device ID {a.dev:02X}")
        for dev in (0x00, 0x10, 0x7F):
            a.dev = dev
            f, d = a.read(0x00010000, 2)
            log(f"RQ1 00010000 with device ID {dev:02X}: {len(f)} frame(s) "
                + "; ".join(hexs(x) for x in f))
    finally:
        a.close()


def cmd_chan(n: int):
    """Q7: select channel n (0 PANEL, 1-4 A, 5-8 B) by writing the current
    channel in editor mode; log what the amp answers and pushes."""
    log = logger(LOGS / "chan.log")
    a = Amp(log)
    try:
        a.identity()
        a.editor_on()
        _, before = a.read(CURRENT_CHANNEL, 2)
        log(f"current channel before: {hexs(before)}")
        a.dt1(CURRENT_CHANNEL, [0, n])
        for f in a.drain(quiet_ms=800, max_ms=5000):
            pr = a.parse_dt1(f)
            log(f"pushed: {pr[0]:08X}+{len(pr[1])}" if pr else f"pushed: {hexs(f)}")
        _, after = a.read(CURRENT_CHANNEL, 2)
        log(f"current channel after: {hexs(after)} -> {'SWITCHED' if list(after) == [0, n] else 'NOT switched'}")
        _, name = a.read(TEMPORARY, 16)
        log(f"temporary patch name: {bytes(name).decode('ascii', 'replace')!r}")
    finally:
        a.close()


def cmd_chantiming(n: int, g1: float, g2: float, g3: float | None = None):
    """Editor on, wait g1 ms, select channel n, wait g2 ms, editor off; then
    read the channel back. Finds the gaps a fire-and-forget recall needs."""
    log = logger(LOGS / "chan.log")
    a = Amp(log)
    try:
        a.identity()
        a.editor_mode = True
        a.out.send(mido.Message("sysex", data=a.frame(DT1, COMM_MODE, [1])))
        time.sleep(g1 / 1000)
        a.out.send(mido.Message("sysex", data=a.frame(DT1, CURRENT_CHANNEL, [0, n])))
        time.sleep(g2 / 1000)
        a.out.send(mido.Message("sysex", data=a.frame(DT1, COMM_MODE, [0])))
        a.editor_mode = False
        if g3 is not None:
            # Close at once, as a one-shot CLI does, and check from a new session.
            a.close()
            time.sleep(g3 / 1000)
            a = Amp(log)
        time.sleep(1.0)
        a.drain(300)
        _, after = a.read(CURRENT_CHANNEL, 2)
        log(f"chantiming n={n} g1={g1} g2={g2}: channel {hexs(after)} -> "
            f"{'SWITCHED' if list(after) == [0, n] else 'NOT switched'}")
    finally:
        a.close()


def cmd_revtest():
    """Lower the temporary patch's reverb effect level by one, verify, restore."""
    log = logger(LOGS / "revtest.log")
    a = Amp(log)
    patch = MAP["areas"]["patch"]
    p = next(x for x in patch["params"] if x["path"] == "reverb.effect_level")
    addr = add(add(TEMPORARY, int(patch["blocks"][p["block"]]["addr"], 16)), p["off"])
    try:
        a.identity()
        a.editor_on()
        _, orig = a.read(addr, 1)
        assert len(orig) == 1, "could not read the reverb effect level"
        new = max(orig[0] - 1, 0)
        log(f"reverb effect level at {addr:08X}: {orig[0]}; writing {new}")
        a.dt1(addr, [new])
        time.sleep(0.2)
        _, got = a.read(addr, 1)
        log(f"read back {list(got)} -> {'OK' if list(got) == [new] else 'MISMATCH'}")
        a.dt1(addr, [orig[0]])
        time.sleep(0.2)
        _, back = a.read(addr, 1)
        log(f"restored {list(back)} -> {'OK' if back == orig else 'MISMATCH'}")
    finally:
        a.close()


COLOUR_WATCH = [
    "variations.reverb_selected", "reverb.on", "reverb.reverb_type", "delay2.delay_type",
    "variations.reverb_green", "variations.reverb_red", "variations.reverb_yellow",
    "variations.delay2_green", "variations.delay2_red", "variations.delay2_yellow",
    "variations.reverb_layer_green", "variations.reverb_layer_red",
    "variations.reverb_layer_yellow", "panel.reverb", "panel.reverb_led",
]


def temp_addr(path: str) -> int:
    patch = MAP["areas"]["patch"]
    p = next(x for x in patch["params"] if x["path"] == path)
    return addn(add(TEMPORARY, int(patch["blocks"][p["block"]]["addr"], 16)), p["off"])


def cmd_colourtest():
    """Q8: how the reverb colour behaves. Temporary patch and the REVERB
    button only; every step is put back."""
    log = logger(LOGS / "colourtest.log")
    a = Amp(log)

    def state() -> dict[str, int]:
        out = {}
        for path in COLOUR_WATCH:
            _, d = a.read(temp_addr(path), 1, quiet_ms=150)
            out[path] = d[0] if d else -1
        return out

    def show(title: str, s: dict[str, int], base: dict[str, int] | None = None):
        diff = {k: v for k, v in s.items() if base is None or base[k] != v}
        log(f"{title}: {diff if base is not None else s}")

    def pushes(title: str):
        got = a.drain(400)
        for f in got:
            p = a.parse_dt1(f)
            if p:
                log(f"  {title} push {p[0]:08X} = {hexs(p[1])}")

    def write(path: str, v: int):
        a.dt1(temp_addr(path), [v])
        time.sleep(0.25)

    try:
        a.identity()
        a.editor_on()
        a.drain(300)
        orig = state()
        show("start", orig)
        sel = orig["variations.reverb_selected"]
        nxt = (sel + 1) % 3

        # A: write the lit colour only.
        write("variations.reverb_selected", nxt)
        pushes("A")
        show("A after writing reverb_selected", state(), orig)
        write("variations.reverb_selected", sel)
        pushes("A restore")
        show("A restored", state(), orig)

        # B: write the reverb type only (to the next colour's type, if different).
        lit_slot = f"variations.reverb_{['green', 'red', 'yellow'][sel]}"
        other = next((orig[f"variations.reverb_{c}"] for c in ("green", "red", "yellow")
                      if orig[f"variations.reverb_{c}"] != orig["reverb.reverb_type"]), None)
        if other is None:
            other = 4 if orig["reverb.reverb_type"] != 4 else 3
        write("reverb.reverb_type", other)
        pushes("B")
        show(f"B after writing reverb_type {other}", state(), orig)
        write("reverb.reverb_type", orig["reverb.reverb_type"])
        write(lit_slot, orig[lit_slot])
        pushes("B restore")
        show("B restored", state(), orig)

        # C: press the REVERB button, as BTS does.
        cur = state()
        for i in range(4):
            a.dt1(REVERB_BUTTON, [0])
            time.sleep(0.3)
            pushes(f"C press {i + 1}")
            now = state()
            show(f"C after press {i + 1}", now, orig)
            if i > 0 and now == orig:
                log(f"C back to the start after {i + 1} presses")
                break
            cur = now
        final = state()
        if final != orig:
            log("C did not come back by pressing; writing the original values")
            for path in COLOUR_WATCH:
                if not path.startswith("panel.") and final[path] != orig[path]:
                    write(path, orig[path])
            show("C restored", state(), orig)
    finally:
        a.close()


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args or args[0] == "ports":
        print("in:", mido.get_input_names())
        print("out:", mido.get_output_names())
    elif args[0] == "read":
        cmd_read()
    elif args[0] == "listen":
        cmd_listen(int(args[1]) if len(args) > 1 else 120)
    elif args[0] == "rq1":
        cmd_rq1(args[1], args[2])
    elif args[0] == "chantiming":
        cmd_chantiming(int(args[1]), float(args[2]), float(args[3]),
                       float(args[4]) if len(args) > 4 else None)
    elif args[0] == "chan":
        cmd_chan(int(args[1]))
    elif args[0] == "devtest":
        cmd_devtest()
    elif args[0] == "revtest":
        cmd_revtest()
    elif args[0] == "colourtest":
        cmd_colourtest()
    else:
        sys.exit(__doc__)
