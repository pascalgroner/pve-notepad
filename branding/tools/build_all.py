"""Rebuild the whole kit: SVGs (kit.py), PNG sizes (make_icons.py, needs headless Chrome via the
logo-design skill's render_png.py) and the .ico files.

    python tools/build_all.py <path to Hack-Regular.ttf> <path to render_png.py>
"""
import pathlib, shutil, struct, subprocess, sys

here = pathlib.Path(__file__).parent
root = here.parent
font, render = sys.argv[1], sys.argv[2]
py = sys.executable

subprocess.run([py, str(here / "kit.py"), str(root), font], check=True)
tmp_big, tmp_small = root / "_big", root / "_small"
for d in (tmp_big, tmp_small):
    d.mkdir(exist_ok=True)
subprocess.run([py, str(here / "make_icons.py"), str(root / "svg/app-icon.svg"), "48,64,128,180,192,256,512", str(tmp_big), render], check=True)
subprocess.run([py, str(here / "make_icons.py"), str(root / "svg/app-icon-small.svg"), "16,24,32", str(tmp_small), render], check=True)


def ico(files, out):
    data = [(int(f.stem.split("-")[1]), f.read_bytes()) for f in files]
    head = struct.pack("<HHH", 0, 1, len(data))
    off = 6 + 16 * len(data)
    ent, blob = b"", b""
    for s, d in data:
        ent += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), off + len(blob))
        blob += d
    pathlib.Path(out).write_bytes(head + ent + blob)


png = root / "png"
png.mkdir(exist_ok=True)
small = sorted(tmp_small.glob("icon-*.png"), key=lambda p: int(p.stem.split("-")[1]))
big = {int(p.stem.split("-")[1]): p for p in tmp_big.glob("icon-*.png")}
ico(small + [big[48], big[64], big[128], big[256]], png / "app-icon.ico")
ico([small[0], small[2], big[48]], png / "favicon.ico")
for p in small:
    shutil.copy(p, png / f"app-icon-{p.stem.split('-')[1]}.png")
for s in (48, 64, 128, 256, 512):
    shutil.copy(big[s], png / f"app-icon-{s}.png")
shutil.copy(big[180], png / "apple-touch-icon-180.png")
shutil.copy(big[192], png / "icon-192.png")
shutil.copy(big[512], png / "icon-512.png")
shutil.copy(tmp_big / "icon-128.rgba", png / "app-icon-128.rgba")
shutil.rmtree(tmp_big)
shutil.rmtree(tmp_small)
print("kit rebuilt")
