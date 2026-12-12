#!/usr/bin/env python3
"""Create a NEW git repository with one initial commit from the tracked files of the current commit.

    python tools/make_clean_repo.py <empty or new destination folder> [--message "text"]

Use it for the public repository so the old history (analysis notes, early drafts) is not published.
It never touches this repository, never pushes and never creates anything on GitHub. Afterwards:

    cd <destination>
    git remote add origin https://github.com/<user>/pve-notepad.git
    git push -u origin main          # only after the owner has reviewed and agreed
"""
import io
import pathlib
import re
import subprocess
import sys
import tarfile

root = pathlib.Path(__file__).resolve().parent.parent
if len(sys.argv) < 2:
    sys.exit(__doc__)
dest = pathlib.Path(sys.argv[1]).resolve()
msg = None
if "--message" in sys.argv:
    msg = sys.argv[sys.argv.index("--message") + 1]


def git(*args, cwd=root, check=True):
    return subprocess.run(["git", *args], cwd=cwd, check=check, capture_output=True)


if git("status", "--porcelain").stdout.strip():
    sys.exit("The working tree has uncommitted changes: commit them first.")
if dest.exists() and any(dest.iterdir()):
    sys.exit(f"{dest} is not empty.")
dest.mkdir(parents=True, exist_ok=True)

version = re.search(r'(?m)^version = "([^"]+)"', (root / "notepadpve/Cargo.toml").read_text(encoding="utf-8")).group(1)
msg = msg or f"PVE Notepad {version}"
tar = git("archive", "--format=tar", "HEAD").stdout  # tracked files only: ignored files and _archive never come along
# The "data" filter exists from Python 3.12 (and late 3.8+ fixes); the archive is our own repository.
safe = {"filter": "data"} if hasattr(tarfile, "data_filter") else {}
tarfile.open(fileobj=io.BytesIO(tar)).extractall(dest, **safe)

name = git("config", "user.name").stdout.decode().strip()
email = git("config", "user.email").stdout.decode().strip()
git("init", "-q", "-b", "main", cwd=dest)
if name and email:
    git("config", "user.name", name, cwd=dest)
    git("config", "user.email", email, cwd=dest)
git("config", "core.hooksPath", ".githooks", cwd=dest)
git("add", "-A", cwd=dest)
# Windows file systems have no executable bit: take it over from this repository (macOS and Linux need it).
for line in git("ls-files", "-s").stdout.decode().splitlines():
    if line.startswith("100755"):
        git("update-index", "--chmod=+x", line.split("\t", 1)[1], cwd=dest)
git("commit", "-q", "--no-verify", "-m", msg, cwd=dest)  # no bump: the commit is the version itself
n = git("ls-files", cwd=dest).stdout.decode().count("\n")
print(f"{dest}: 1 commit, {n} files, version {version}")
