"""Produce the same flat archive layout on all five targets."""
from pathlib import Path
import sys
from zipfile import ZipFile, ZIP_DEFLATED

target, platform = sys.argv[1:]
root = Path(__file__).resolve().parents[1]
binary = "etcd-plugin.exe" if platform == "win-x64" else "etcd-plugin"
output = root / "dist"
output.mkdir(exist_ok=True)
with ZipFile(output / f"etcd-plugin-{platform}.zip", "w", ZIP_DEFLATED) as archive:
    for path in (root / "target" / target / "release" / binary, root / ".tabularium", root / "LICENSE"):
        archive.write(path, path.name)
