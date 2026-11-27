r"""Extract BOSS TONE STUDIO for KATANA MkII's embedded web UI (HTML/JS).

Like IR Loader, the exe carries a plain, unencrypted zip of its html/ folder.
This slices it out from the first local-file header to the end-of-central-
directory record. The output is Roland's code: local reference only, never
commit it (see .gitignore).

    py reference/extract_bts_ui.py "C:\Program Files (x86)\BOSS\BOSS TONE STUDIO for KATANA MkII\BOSS TONE STUDIO for KATANA MkII.exe" reference/bts-ui
"""
import io, struct, sys, zipfile

exe, out = sys.argv[1], sys.argv[2]
d = open(exe, "rb").read()
start = d.find(b"PK\x03\x04")
eocd = d.rfind(b"PK\x05\x06")
if start < 0 or eocd < 0:
    sys.exit("no embedded zip found")
comment_len = struct.unpack("<H", d[eocd + 20:eocd + 22])[0]
zipfile.ZipFile(io.BytesIO(d[start:eocd + 22 + comment_len])).extractall(out)
print("extracted to", out)
