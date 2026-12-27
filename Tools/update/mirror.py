"""Publish complete, verified tag releases without access to the game or Docker."""
import hashlib
import json
import re
import shutil
import tempfile
import time
import urllib.request
from pathlib import Path

from server_update import ASSET_LIMIT, HTTPSOnly, RELEASES, ZIP, fetch, verify_run, version

ROOT = Path("/data")
MANIFEST = "Snowstrike-update.json"
FILES = (MANIFEST, "Snowstrike-Windows.pck", "Snowstrike-macOS.pck",
         "SETUP-SnowStrike-Windows.exe", "SETUP-SnowStrike-macOS.pkg", ZIP)


def download(url, path, digest):
    sha = hashlib.sha256()
    size = 0
    with urllib.request.build_opener(HTTPSOnly()).open(url, timeout=60) as response, path.open("xb") as out:
        if response.status != 200:
            raise ValueError("Unexpected status for " + path.name)
        while chunk := response.read(1024 * 1024):
            size += len(chunk)
            if size > ASSET_LIMIT:
                raise ValueError("Oversized " + path.name)
            sha.update(chunk)
            out.write(chunk)
    if not size or sha.hexdigest() != digest:
        raise ValueError("Invalid download " + path.name)


def sync():
    latest = ROOT/"latest"
    # Earlier releases have no checksum attestation in Actions.
    current = latest.resolve().name if latest.is_symlink() else "v0.9.15"
    raw = fetch(RELEASES+"latest/download/"+MANIFEST, 65536)
    info = json.loads(raw)
    tag = info["version"]
    if version(tag) <= version(current):
        return
    base = RELEASES+"download/"+tag+"/"
    sums = fetch(base+"SHA256SUMS", 4096)
    verify_run(info, hashlib.sha256(sums).hexdigest(), "Mirror ")
    entries = [line.split("  ", 1) for line in sums.decode("ascii").splitlines()]
    hashes = {name: sha for sha, name in entries}
    if (len(entries) != len(FILES) or set(hashes) != set(FILES)
            or not all(re.fullmatch("[a-f0-9]{64}", sha) for sha in hashes.values())
            or hashes[MANIFEST] != hashlib.sha256(raw).hexdigest() or info["schema"] != 1):
        raise ValueError("Unexpected release checksums")
    dest = ROOT/tag
    if not dest.exists():
        with tempfile.TemporaryDirectory(dir=ROOT) as folder:
            stage = Path(folder)
            (stage/MANIFEST).write_bytes(raw)
            (stage/"SHA256SUMS").write_bytes(sums)
            for name in FILES[1:]:
                download(base+name, stage/name, hashes[name])
            stage.chmod(0o755)
            stage.rename(dest)
    link = ROOT/".next"
    link.unlink(missing_ok=True)
    link.symlink_to(tag)
    link.replace(latest)
    print("Published", tag)
    tags = [p for p in ROOT.iterdir() if re.fullmatch(r"v\d+\.\d+\.\d+", p.name)]
    for old in sorted(tags, key=lambda p: version(p.name))[:-3]:
        shutil.rmtree(old)


if __name__ == "__main__":
    while True:
        try:
            sync()
        except Exception as error:
            print("Mirror retry in 5 minutes:", type(error).__name__, str(error))
        time.sleep(300)
