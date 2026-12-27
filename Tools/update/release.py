"""Prepare client packs only inside the disposable GitHub Actions checkout."""
import hashlib
import json
import os
import re
import shutil
import sys
import zipfile
from pathlib import Path

BUILD = Path("Build")
TAG = re.compile(r"v(?:0|[1-9][0-9]{0,7})(?:\.(?:0|[1-9][0-9]{0,7})){2}")


def metadata():
    tag = os.environ["GITHUB_REF_NAME"] if os.environ["GITHUB_EVENT_NAME"] == "push" else "v0.0.0"
    if not TAG.fullmatch(tag):
        raise ValueError("Expected a stable vMAJOR.MINOR.PATCH tag")
    return {"schema": 1, "version": tag, "runtime": os.environ["GODOT_VERSION"]}


def prepare():
    BUILD.mkdir(exist_ok=True)
    info = metadata()
    version = info["version"][1:]
    path = Path("export_presets.cfg")
    data = path.read_text(encoding="utf-8")
    if data.index("name=\"Windows\"") > data.index("binary_format/embed_pck=true"):
        raise ValueError("Windows must be the first preset")
    data = data.replace("binary_format/embed_pck=true", "binary_format/embed_pck=false", 1)
    data = re.sub(r'application/(file|product)_version="[^"]+"',
                  lambda m: f'application/{m[1]}_version="{version}.0"', data)
    data = re.sub(r'application/short_version="[^"]+"', f'application/short_version="{version}"', data)
    path.write_text(data, encoding="utf-8")
    Path("Tools/bootstrap/bundle.json").write_text(json.dumps(info), encoding="utf-8")
    (BUILD/"version.txt").write_text(version, encoding="ascii")
    # Keep the updatable stage in the same verified game PCK, away from the installed launcher.
    source = Path("Tools/bootstrap")
    stage = Path("Launcher")
    stage.mkdir(exist_ok=True)
    for name in ("launch.tscn", "launch.gd", "versions.gd", "PixelifySans.ttf", "PixelifySans-OFL.txt"):
        shutil.copyfile(source/name, stage/name)
    for name in ("launch.tscn", "launch.gd"):
        script = stage/name
        text = script.read_text(encoding="utf-8")
        for dep in ("launch.gd", "versions.gd", "PixelifySans.ttf"):
            text = text.replace("res://"+dep, "res://Launcher/"+dep)
        script.write_text(text, encoding="utf-8")


def publish():
    from server_update import FILES, ZIP
    with zipfile.ZipFile(BUILD/ZIP) as archive:
        if sorted(archive.namelist()) != sorted(FILES):
            raise ValueError(f"Unexpected server files: {archive.namelist()}")
    info = metadata()
    info["run"] = int(os.environ["GITHUB_RUN_ID"])
    assets = {}
    for name in ("Snowstrike-Windows.pck", "Snowstrike-macOS.pck", "Snowstrike-LinuxServer.zip"):
        path = BUILD/name
        if not 0 < path.stat().st_size <= 512 * 1024**2:
            raise ValueError("Invalid asset size " + name)
        assets[name] = dict(size=path.stat().st_size, sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    info["assets"] = assets
    (BUILD/"Snowstrike-update.json").write_text(json.dumps(info, indent=2)+"\n", encoding="utf-8")


if __name__ == "__main__":
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("Release packaging is restricted to GitHub Actions")
    {"prepare": prepare, "publish": publish}[sys.argv[1]]()
