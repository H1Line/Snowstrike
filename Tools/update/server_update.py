"""Official Linux deployment only. Install exclusively from successful tag builds."""
import argparse
import hashlib
import io
import json
import re
import shutil
import subprocess
import tempfile
import time
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path("/opt/snowstrike")
STATE = Path("/opt/.snowstrike-update")
RELEASES = "https://github.com/H1Line/Snowstrike/releases/"
API = "https://api.github.com/repos/H1Line/Snowstrike/actions/runs/"
ZIP = "Snowstrike-LinuxServer.zip"
ASSET_LIMIT = 512 * 1024**2
FILES = {"SnowstrikeServer.x86_64", "Dockerfile", "compose.yaml", "online.yaml",
         "server.py", "start-vps.sh", "Godot-LICENSE.txt", "Godot-COPYRIGHT.txt",
         "version.txt", "server_update.py", "snowstrike-update.timer", "snowstrike-update.service"}
SERVICES = ("server", "bots", "rooms")
LIVE = "snowstrike-server:latest"
BACKUP = "snowstrike-server:previous"
STAGED = "snowstrike-stage-server:latest"


def version(text):
    if not isinstance(text, str) or not re.fullmatch(r"v(?:0|[1-9][0-9]{0,7})(?:\.(?:0|[1-9][0-9]{0,7})){2}", text):
        raise ValueError("Invalid version")
    return tuple(map(int, text[1:].split(".")))


class HTTPSOnly(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if not newurl.startswith("https://"):
            raise ValueError("Insecure redirect")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch(url, limit=1024**2):
    with urllib.request.build_opener(HTTPSOnly()).open(url, timeout=30) as response:
        data = response.read(limit+1)
        if response.status != 200 or len(data) > limit:
            raise ValueError("Unexpected response from GitHub")
        return data


def verify_run(info, digest, job_prefix="Release server "):
    run_id = info["run"]
    if type(run_id) is not int or run_id <= 0:
        raise ValueError("Missing Actions run")
    url = API + str(run_id)
    run = json.loads(fetch(url))
    if (run["path"] != ".github/workflows/release.yml" or run["head_branch"] != info["version"]
            or run["event"] != "push" or run["conclusion"] != "success"):
        raise ValueError("Release workflow not successful for this tag")
    jobs = json.loads(fetch(url+"/jobs"))["jobs"]
    if not any(j["name"] == job_prefix+digest and j["conclusion"] == "success" for j in jobs):
        raise ValueError("Digest does not match the Actions job")


def unpack(data, item, tag, stage):
    if len(data) != item["size"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
        raise ValueError("Invalid server download")
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        if len(archive.namelist()) != len(FILES) or set(archive.namelist()) != FILES:
            raise ValueError("Unexpected archive layout")
        if sum(f.file_size for f in archive.infolist()) > 1024**3:
            raise ValueError("Server files too large")
        for name in FILES:
            with archive.open(name) as source, (stage/name).open("xb") as target:
                shutil.copyfileobj(source, target)
    if (stage/"version.txt").read_text().strip() != tag:
        raise ValueError("Version mismatch")
    for name in ("SnowstrikeServer.x86_64", "start-vps.sh"):
        (stage/name).chmod(0o755)
    compile((stage/"server_update.py").read_bytes(), "server_update.py", "exec")
    compile((stage/"server.py").read_bytes(), "server.py", "exec")


def docker(*args, cwd=ROOT, check=True):
    return subprocess.run(["docker", *args], cwd=cwd, check=check, timeout=240).returncode == 0


def compose(*args, **kwargs):
    return docker("compose", "-p", "snowstrike", "-f", "compose.yaml", "-f", "online.yaml", *args, **kwargs)


def marker(name):
    return all(compose("exec", "-T", service, "test", "-f", "/tmp/snowstrike-"+name, check=False)
               for service in SERVICES)


def restart():
    compose("up", "-d", "--no-build", "--force-recreate", "-t", "5", "--wait", "--wait-timeout", "75")
    for _ in range(25):
        if marker("ready"):
            return
        time.sleep(1)
    raise RuntimeError("Game services not ready")


def replace_files(source):
    for name in sorted(FILES):
        dest = ROOT/name
        tmp = STATE/("incoming-"+name)
        shutil.copy2(source/name, tmp)
        tmp.replace(dest)


def rollback():
    print("Restoring previous server", flush=True)
    replace_files(STATE/"previous")
    docker("image", "tag", BACKUP, LIVE)
    restart()
    (STATE/"pending").unlink()


def deploy(stage):
    compose("config", "-q", cwd=stage)
    docker("compose", "-p", "snowstrike-stage", "-f", "compose.yaml", "build", "server", cwd=stage)
    previous = STATE/"previous"
    previous.mkdir(exist_ok=True)
    for name in FILES:
        shutil.copy2(ROOT/name, previous/name)
    docker("image", "tag", LIVE, BACKUP)
    try:
        for service in SERVICES:
            compose("exec", "-T", service, "sh", "-ec",
                    "rm -f /tmp/snowstrike-idle; touch /tmp/snowstrike-drain")
        time.sleep(1.5)
        if not marker("idle"):
            print("Match, queue or reward in progress. Deferring.")
            return
        (STATE/"pending").touch()
        try:
            replace_files(stage)
            docker("image", "tag", STAGED, LIVE)
            restart()
        except Exception:
            rollback()
            raise
        (STATE/"pending").unlink()
    finally:
        for service in SERVICES:
            compose("exec", "-T", service, "rm", "-f", "/tmp/snowstrike-drain",
                    "/tmp/snowstrike-idle", check=False)


def main(check):
    if (STATE/"pending").exists():
        if check:
            raise RuntimeError("Interrupted deployment needs rollback")
        rollback()
        return
    local = (ROOT/"version.txt").read_text().strip()
    info = json.loads(fetch(RELEASES+"latest/download/Snowstrike-update.json", 65536))
    tag = info["version"]
    if version(tag) <= version(local):
        print("Up to date", local)
        return
    item = info["assets"][ZIP]
    size = item["size"]
    if (info["schema"] != 1 or type(size) is not int or not 0 < size <= ASSET_LIMIT
            or not re.fullmatch("[0-9a-f]{64}", item["sha256"])):
        raise ValueError("Invalid release metadata")
    verify_run(info, item["sha256"])
    print("Available", tag, flush=True)
    if check or not marker("free"):
        return
    with tempfile.TemporaryDirectory(dir=STATE) as folder:
        stage = Path(folder)
        unpack(fetch(RELEASES+"download/"+tag+"/"+ZIP, size), item, tag, stage)
        deploy(stage)


if __name__ == "__main__":
    import fcntl
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="Only check the release and workflow")
    args = parser.parse_args()
    if args.check:
        main(True)
    else:
        with Path("/run/snowstrike-update.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            STATE.mkdir(mode=0o700, exist_ok=True)
            main(False)
