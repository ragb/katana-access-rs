r"""Extract value names and display formats from BOSS TONE STUDIO's layout
(export/layout.div + export/item.json).

For every UI item bound to a parameter (`pid` = "<root>%<block>%<byte offset>"):

- a select box or radio group gives names: option i shows value
  list_order[i] (or i without a list_order);
- a list stringer gives names indexed by display value;
- a format stringer gives a JavaScript display expression (units, signs).

Prints JSON {pid: [{"id", "values"?: {value: name}, "format"?: str}]}.

    py tools/gen/btsnames.py reference/bts-ui/html > reference/names.json

The layout is Roland's code; the output is local reference only.
"""
import html
import json
import re
import sys

root = sys.argv[1]
items = json.load(open(f"{root}/export/item.json", encoding="utf-8-sig"))
layout = open(f"{root}/export/layout.div", encoding="utf-8-sig").read()

OPT = re.compile(r'<a href="#" class="elf-select-box-option-control"[^>]*>(.*?)</a>', re.S)


def text(s):
    s = re.sub(r"<br\s*/?>", " ", s)
    return " ".join(html.unescape(re.sub(r"<[^>]+>", " ", s)).split())


def element(iid):
    """The opening tag and body of element `iid` (up to the next sibling id)."""
    k = layout.find(f'id="{iid}"')
    if k < 0:
        return None, None
    start = layout.rfind("<", 0, k)
    tag_end = layout.find(">", k)
    end = layout.find('<div id="', tag_end)
    return layout[start:tag_end + 1], layout[tag_end + 1:end if end > 0 else tag_end + 4000]


def select_names(iid, it):
    i = layout.find(f'id="{iid}-box"')
    if i < 0:
        return None
    j = layout.find("</div>", i)
    names = [text(t) for t in OPT.findall(layout[i:j])]
    if not names:
        return None
    order = it.get("list_order") or list(range(len(names)))
    return {int(v): n for v, n in zip(order, names)}


def radio_names(iid):
    _, body = element(iid)
    if body is None:
        return None
    out = {}
    for rid, val in re.findall(r'<input type="radio" id="' + re.escape(iid) + r'-(\d+)"[^>]*value="(-?\d+)"', body):
        m = re.search(r'<label for="' + re.escape(iid) + "-" + rid + r'"[^>]*>(.*?)</label>', body, re.S)
        out[int(val)] = text(m.group(1)) if m else ""
    return out if any(out.values()) else None


def stringer(sid):
    tag, body = element(sid)
    if tag is None:
        return {}
    fmt = re.search(r'format="([^"]*)"', tag)
    if fmt and fmt.group(1):
        return {"format": html.unescape(fmt.group(1))}
    hidden = re.search(r'<div style="display:none;">(.*?)</div>', body, re.S)
    if hidden:
        names = [text(p) for p in re.findall(r"<p[^>]*>(.*?)</p>", hidden.group(1), re.S)]
        return {"list": names}
    return {}


out = {}
for iid, it in items.items():
    pid = it.get("pid")
    if not pid:
        continue
    e = {"id": iid}
    v = select_names(iid, it) or radio_names(iid)
    if v:
        e["values"] = v
    if it.get("stringer"):
        s = stringer(it["stringer"])
        if "format" in s:
            e["format"] = s["format"]
        elif s.get("list"):
            e["list"] = s["list"]
    for k in ("min", "max"):
        tag, _ = element(iid)
        m = tag and re.search(rf'\b{k}="(-?\d+)"', tag)
        if m:
            e[k] = int(m.group(1))
    if len(e) > 1:
        out.setdefault(pid, []).append(e)

json.dump(out, sys.stdout, indent=1, ensure_ascii=False)
