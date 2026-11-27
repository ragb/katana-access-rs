"""Parse BOSS TONE STUDIO for KATANA MkII's address_map.js.

Shared by gen_map.py (Rust tables) and ad-hoc inspection:

    py tools/gen/btsmap.py reference/bts-ui/html/js/config/address_map.js

address_map.js is Roland's code and is never committed; re-extract it with
reference/extract_bts_ui.py.
"""
import re
import sys

ENC = {
    "INTEGER1x7": ("I7", 1),
    "INTEGER2x4": ("N2", 2),
    "INTEGER4x4": ("N4", 4),
    "INTEGER2x7": ("I14", 2),
}

ROW = re.compile(
    r"\{\s*addr:(0x[0-9A-Fa-f]+),\s*size:\s*([^,]+?)\s*,\s*ofs:\s*(-?\d+)\s*,\s*"
    r"init:\s*('[^']*'|-?\d+)\s*,\s*min:\s*(-?\d+)\s*,\s*max:\s*(-?\d+)\s*,\s*name:'([^']*)'\s*\}\s*,?"
    r"[ \t]*(?://[ \t]*(\S*)(.*))?"
)
CHILD = re.compile(r"\{\s*addr:\s*(0x[0-9A-Fa-f]+),\s*size:\s*0,\s*child:\s*(\w+),\s*name:\s*'([^']*)'\s*\}")


def pack(wire):
    """Wire address (four 7-bit bytes) -> 28-bit integer (BTS `nibble()`)."""
    return ((wire & 0x7F000000) >> 3) | ((wire & 0x007F0000) >> 2) | ((wire & 0x00007F00) >> 1) | (wire & 0x7F)


def unpack(v):
    """28-bit integer -> wire address (BTS `_7bitize()`)."""
    return ((v & 0x0FE00000) << 3) | ((v & 0x001FC000) << 2) | ((v & 0x00003F80) << 1) | (v & 0x7F)


def wire_str(w):
    return " ".join(f"{(w >> s) & 0x7F:02X}" for s in (24, 16, 8, 0))


def parse(src):
    """Return {var_name: [items]}; an item is a param dict or a child tuple."""
    blocks = {}
    for m in re.finditer(r"var (\w+) = \[(.*?)\n\s*\];", src, re.S):
        items = []
        for line in m.group(2).splitlines():
            code = line.strip()
            if code.startswith("//") or not code:
                continue
            r = ROW.search(line)
            if r:
                a, sz, ofs, init, mn, mx, name, prm, rest = r.groups()
                sz = sz.strip()
                if sz in ENC:
                    enc, n = ENC[sz]
                elif sz.startswith("(PADDING"):
                    enc, n = "PAD", int(re.search(r"0x([0-9A-Fa-f]+)", sz).group(1), 16)
                else:
                    enc, n = "TEXT", int(sz)
                items.append(dict(
                    off=pack(int(a, 16)), enc=enc, n=n, ofs=int(ofs), min=int(mn), max=int(mx),
                    name=name, prm=(prm or "").strip(),
                    note=(rest or "").strip().lstrip("/").strip(),
                    init=None if init.startswith("'") else int(init),
                    text_init=init.strip("'") if init.startswith("'") else None,
                ))
                continue
            c = CHILD.search(line)
            if c:
                items.append((pack(int(c.group(1), 16)), c.group(2), c.group(3)))
        blocks[m.group(1)] = items
    return blocks


def roots(src):
    m = re.search(r"this\.root = \[(.*?)\];", src, re.S)
    return [(int(a, 16), c, n) for a, c, n in
            re.findall(r"addr:\s*(0x[0-9A-Fa-f]+),\s*size:\s*0,\s*child:\s*(\w+),\s*name:\s*'([^']*)'",
                       m.group(1))]


def main():
    src = open(sys.argv[1], encoding="utf-8").read()
    blocks = parse(src)
    for name, items in blocks.items():
        if items and isinstance(items[0], tuple):
            continue
        print(f"== {name}")
        for p in items:
            if p["enc"] == "PAD":
                print(f"  {p['off']:5X} pad {p['n']}")
                continue
            print(f"  {p['off']:5X} {p['enc']:4} {p['n']:2} ofs={p['ofs']:<4} {p['min']:>5}..{p['max']:<5} "
                  f"init={p['init'] if p['init'] is not None else repr(p['text_init'])} "
                  f"{p['name']!r:28} {p['prm']} {p['note']}")


if __name__ == "__main__":
    main()
