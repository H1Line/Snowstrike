"""Offline checks. No Docker daemon or network required."""
import hashlib
import io
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import mirror
import server_update as updater


class UpdateTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        base = Path(temp.name)
        self.live, self.stage, self.state = [base/name for name in ("live", "stage", "state")]
        for path in (self.live, self.stage, self.state):
            path.mkdir()
        for name in updater.FILES:
            (self.live/name).write_bytes(b"old")
        (self.live/".env").write_bytes(b"keep")
        for name, value in (("ROOT", self.live), ("STATE", self.state)):
            p = patch.object(updater, name, value)
            p.start()
            self.addCleanup(p.stop)
        for name in ("docker", "compose", "marker", "restart"):
            p = patch.object(updater, name)
            setattr(self, name, p.start())
            self.addCleanup(p.stop)
        delay = patch("server_update.time.sleep")
        delay.start()
        self.addCleanup(delay.stop)

    def archive(self, extra=None):
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            for name in updater.FILES:
                archive.writestr(name, "v0.10.0" if name == "version.txt" else "new")
            if extra:
                archive.writestr(extra, "bad")
        raw = data.getvalue()
        return raw, {"size": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}, "v0.10.0", self.stage

    def test_mirror_switches_only_after_verification(self):
        tag = "v0.10.0"
        manifest = json.dumps(dict(schema=1, version=tag, run=12)).encode()
        files = {name: name.encode() for name in mirror.FILES}
        files[mirror.MANIFEST] = manifest
        sums = "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n"
                       for name, data in files.items()).encode()
        run = dict(path=".github/workflows/release.yml", head_branch=tag, event="push", conclusion="success")
        jobs = [dict(name="Mirror "+hashlib.sha256(sums).hexdigest(), conclusion="success")]
        with patch.object(mirror, "ROOT", self.live), patch.object(mirror, "fetch", side_effect=[manifest, sums]*3), \
                patch.object(updater, "fetch", side_effect=[json.dumps(run), json.dumps(dict(jobs=jobs))]*3), \
                patch("urllib.request.build_opener") as opener:
            latest = self.live/"latest"
            latest.symlink_to("v0.9.16")
            def reply(url, timeout):
                response = io.BytesIO(files[url.split("/")[-1]])
                response.status = 200
                return response
            opener.return_value.open.side_effect = TimeoutError
            with self.assertRaises(TimeoutError):
                mirror.sync()
            opener.return_value.open.side_effect = reply
            files[updater.ZIP] = b"corrupt"
            with self.assertRaisesRegex(ValueError, "Invalid download"):
                mirror.sync()
            self.assertEqual(latest.readlink(), Path("v0.9.16"))
            self.assertFalse((self.live/tag).exists())
            files[updater.ZIP] = updater.ZIP.encode()
            mirror.sync()
            self.assertEqual(latest.readlink(), Path(tag))
            self.assertEqual((latest/"SHA256SUMS").read_bytes(), sums)
            for name, data in files.items():
                self.assertEqual((latest/name).read_bytes(), data)

    def test_bad_archive(self):
        raw, item, tag, stage = self.archive()
        with self.assertRaises(ValueError):
            updater.unpack(raw[:-1]+b"!", item, tag, stage)
        with self.assertRaises(ValueError):
            updater.unpack(*self.archive("../escape"))
        self.assertEqual(list(stage.iterdir()), [])

    def test_defer(self):
        updater.unpack(*self.archive())
        self.marker.return_value = False
        updater.deploy(self.stage)
        self.restart.assert_not_called()
        self.assertEqual((self.live/"version.txt").read_bytes(), b"old")

    def test_rollback(self):
        updater.unpack(*self.archive())
        self.restart.side_effect = [RuntimeError("unhealthy"), None]
        with self.assertRaisesRegex(RuntimeError, "unhealthy"):
            updater.deploy(self.stage)
        self.assertEqual(self.restart.call_count, 2)
        self.docker.assert_called_with("image", "tag", updater.BACKUP, updater.LIVE)
        self.assertFalse((self.state/"pending").exists())
        self.assertEqual((self.live/".env").read_bytes(), b"keep")
        for name in updater.FILES:
            self.assertEqual((self.live/name).read_bytes(), b"old")

    def test_update(self):
        updater.unpack(*self.archive())
        updater.deploy(self.stage)
        self.assertEqual((self.live/"version.txt").read_text(), "v0.10.0")
        self.assertEqual((self.state/"previous"/"version.txt").read_bytes(), b"old")
        self.assertEqual((self.live/".env").read_bytes(), b"keep")


if __name__ == "__main__":
    unittest.main()
