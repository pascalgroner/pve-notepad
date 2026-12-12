#!/usr/bin/env python3
"""Pack one release archive: pve-notepad-<version>-<os>-<arch>.(zip|tar.gz) in <outdir>.

    python tools/package.py <os> <arch> <binary> <outdir> [--version X]

os: windows | macos | linux.  macOS: the binary is wrapped in PVE Notepad.app (unsigned, ad-hoc signed by the workflow).
The version comes from notepadpve/Cargo.toml unless given.
"""
import io
import pathlib
import re
import shutil
import sys
import tarfile
import zipfile

root = pathlib.Path(__file__).resolve().parent.parent
os_name, arch, binary, outdir = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4])
version = re.search(r'(?m)^version = "([^"]+)"', (root / "notepadpve/Cargo.toml").read_text(encoding="utf-8")).group(1)
if "--version" in sys.argv:
    version = sys.argv[sys.argv.index("--version") + 1]
outdir.mkdir(parents=True, exist_ok=True)
base = f"pve-notepad-{version}-{os_name}-{arch}"
docs = ["LICENSE", "THIRD-PARTY-NOTICES.md", "README.md"]
exe_name = "notepadpve.exe" if os_name == "windows" else "notepadpve"
readme = f"PVE Notepad {version} ({os_name} {arch})\n\nRun {exe_name}. Settings, log and backups are kept next to the program when its folder is writable.\nhttps://github.com/pascalgroner/pve-notepad\n"

files = []  # (archive path, bytes, mode)
if os_name == "macos":
    app = "PVE Notepad.app/Contents"
    plist = (root / "packaging/macos/Info.plist").read_text(encoding="utf-8").replace("@VERSION@", version)
    files += [(f"{app}/MacOS/notepadpve", binary.read_bytes(), 0o755), (f"{app}/Info.plist", plist.encode(), 0o644),
              (f"{app}/Resources/notepadpve.icns", (root / "notepadpve/assets/icon/notepadpve.icns").read_bytes(), 0o644)]
else:
    files.append((exe_name, binary.read_bytes(), 0o755))
    pdb = binary.with_suffix(".pdb")
    if os_name == "windows" and pdb.exists():
        files.append(("notepadpve.pdb", pdb.read_bytes(), 0o644))  # readable crash traces
    if os_name == "linux":
        files += [("notepadpve.desktop", (root / "packaging/linux/notepadpve.desktop").read_bytes(), 0o644),
                  ("notepadpve.png", (root / "notepadpve/assets/icon/notepadpve-256.png").read_bytes(), 0o644)]
for d in docs:
    files.append((d, (root / d).read_bytes(), 0o644))
files.append(("VERSION.txt", readme.encode(), 0o644))

if os_name == "linux":
    path = outdir / f"{base}.tar.gz"
    with tarfile.open(path, "w:gz") as t:
        for name, data, mode in files:
            ti = tarfile.TarInfo(f"{base}/{name}")
            ti.size, ti.mode = len(data), mode
            t.addfile(ti, io.BytesIO(data))
else:
    path = outdir / f"{base}.zip"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data, mode in files:
            zi = zipfile.ZipInfo(f"{base}/{name}" if os_name == "windows" else name)
            zi.external_attr = (0o100000 | mode) << 16
            zi.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(zi, data)
print(path)
