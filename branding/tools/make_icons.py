"""Render icon.svg at several sizes with headless Chrome (via render_png.py), crop the window-chrome
padding off, and write exact PNGs, a multi-size .ico (PNG-compressed) and a raw RGBA file."""
import struct, subprocess, sys, zlib, pathlib

here = pathlib.Path(__file__).parent
S = sys.argv[4]  # render_png.py of the logo-design skill
src = sys.argv[1] if len(sys.argv) > 1 else "icon.svg"
sizes = [int(x) for x in (sys.argv[2] if len(sys.argv) > 2 else "16,24,32,48,64,128,256").split(",")]


def decode(path):
    d = path.read_bytes()
    assert d[:8] == b"\x89PNG\r\n\x1a\n"
    pos, idat, w, h, ct, bd = 8, b"", 0, 0, 0, 0
    while pos < len(d):
        n, t = struct.unpack(">I4s", d[pos:pos + 8])
        body = d[pos + 8:pos + 8 + n]
        if t == b"IHDR":
            w, h, bd, ct, _, _, il = struct.unpack(">IIBBBBB", body)
            assert bd == 8 and il == 0 and ct in (2, 6), (bd, ct, il)
        elif t == b"IDAT":
            idat += body
        pos += 12 + n
    bpp = 4 if ct == 6 else 3
    raw = zlib.decompress(idat)
    stride = w * bpp
    rows, prev = [], bytearray(stride)
    i = 0
    for _ in range(h):
        f = raw[i]
        line = bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        rows.append(line)
        prev = line
    if bpp == 3:
        rows = [bytearray(b for px in range(w) for b in (*r[px * 3:px * 3 + 3], 255)) for r in rows]
    return w, h, rows


def encode(w, h, rows):
    raw = b"".join(b"\x00" + bytes(r) for r in rows)

    def chunk(t, b):
        c = struct.pack(">I", len(b)) + t + b
        return c + struct.pack(">I", zlib.crc32(t + b) & 0xFFFFFFFF)

    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


out = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else here / "out"
out.mkdir(exist_ok=True)
pngs = {}
for s in sizes:
    html = here / f"_r{s}.html"
    html.write_text(f'<html><body style="margin:0;background:transparent"><img src="{src}" width="{s}" height="{s}" style="display:block"></body></html>')
    shot = here / f"_r{s}.png"
    subprocess.run([sys.executable, S, str(html), "-o", str(shot), "--width", str(s + 20), "--height", str(s + 140)], check=True, capture_output=True)
    w, h, rows = decode(shot)
    crop = [r[:s * 4] for r in rows[:s]]
    data = encode(s, s, crop)
    (out / f"icon-{s}.png").write_bytes(data)
    pngs[s] = data
    if s == 128:
        (out / "icon-128.rgba").write_bytes(b"".join(bytes(r) for r in crop))
    html.unlink()
    shot.unlink()

print("ok", sorted(p.name for p in out.iterdir()))
