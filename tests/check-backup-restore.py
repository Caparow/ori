#!/usr/bin/env python3
"""Exercise project snapshot, managed evidence retention, and relocation in an isolated daemon."""

import argparse
import base64
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

from support.daemon import Daemon
from support.backup import copy_snapshot


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check(binary, directory):
    project = directory / "source"
    project.mkdir()
    relocated = directory / "relocated"
    home = directory / "home"
    env = dict(os.environ, ORI_HOME=str(home))
    with ExitStack() as stack:
        base = Daemon(stack, binary, home, env, cwd=directory, exit_seconds=15).cli

        def invoke(cwd, *args, expected_code=0):
            result = subprocess.run(base + list(args), cwd=cwd, env=env, text=True, capture_output=True, timeout=15)
            assert result.returncode == expected_code, (args, result.stdout, result.stderr)
            return result.stdout

        def request(cwd, *args):
            return json.loads(invoke(cwd, *args, "--json"))

        invoke(project, "project", "add")
        task_id = request(project, "task", "add", "--type", "task", "--title", "Verify retained evidence",
                          "--desc", "Exercise backup and relocation", "--author", "test", "--session", "restore")["id"]
        owner = ["--task", task_id]
        source_file = directory / "report.bin"
        payloads = [bytes(range(256)) * 549, bytes(range(255, -1, -1)) * 805]
        revisions = []
        for data in payloads:
            source_file.write_bytes(data)
            guard = ["--if-revision", str(revisions[-1]["revision"])] if revisions else []
            receipt = request(project, "artifact", "add", *owner, "--name", "report", str(source_file), *guard)
            assert receipt["size"] == len(data) and receipt["sha256"] == digest(data)
            revisions.append(receipt)
            if len(revisions) == 1:
                request(project, "task", "log", task_id, "Verified first revision", "--artifact", "report")

        external = directory / "never-created"
        request(project, "artifact", "link", "--name", "external", str(external))
        staged = request(project, "artifact", "upload", "begin", "--name", "draft", "--filename", "unfinished")
        fragment = b"unfinished evidence must stay private"
        request(project, "artifact", "upload", "chunk", staged["upload"], "--offset", "0",
                "--sha256", digest(fragment), "--bytes-base64", base64.b64encode(fragment).decode("ascii"))
        orphan = project / ".ori" / "storage" / "fixture-unreferenced"
        orphan.write_bytes(b"created only in this disposable fixture")
        stage = Path(".ori/storage/.staging") / staged["upload"]
        assert (project / stage).read_bytes() == fragment
        copied = copy_snapshot(project, relocated)
        assert not (relocated / stage).exists()
        assert {r["storage_key"] for r in revisions} <= copied
        assert not (relocated / ".ori" / "storage" / orphan.name).exists()
        assert not any(p.name == "unfinished" for p in (relocated / ".ori").rglob("*"))
        invoke(relocated, "project", "add")
        assert request(relocated, "artifact", "show", *owner, "--name", "report")["revision"] == revisions[-1]["revision"]
        for i, receipt in enumerate(revisions):
            rev = str(receipt["revision"])
            result = request(relocated, "artifact", "show", *owner, "--name", "report", "--revision", rev)
            assert Path(result["path"]) == relocated / ".ori" / receipt["storage_key"]
            saved = directory / f"saved-{i}"
            request(relocated, "artifact", "save", *owner, "--name", "report", "--revision", rev, "-o", str(saved))
            assert saved.read_bytes() == payloads[i]
        assert request(relocated, "artifact", "show", "--name", "external")["location"] == str(external)
        history = request(relocated, "task", "history", task_id)
        pin = next(e["artifact"] for e in history["events"] if e.get("text") == "Verified first revision")
        assert pin["revision"] == revisions[0]["revision"] and pin["sha256"] == revisions[0]["sha256"]
        assert pin["project"] == str(relocated) and pin["task_id"] == task_id
        assert Path(pin["path"]) == relocated / ".ori" / revisions[0]["storage_key"]
        assert Path(pin["path"]).read_bytes() == payloads[0]
        assert not external.exists()
        invoke(relocated, "artifact", "show", "--name", "draft", expected_code=2)
        invoke(relocated, "artifact", "upload", "status", staged["upload"], expected_code=2)
        assert set(json.loads(invoke(project, "project", "list", "--json"))["projects"]) == {str(project), str(relocated)}
        print("Relocated snapshot verified: historical and current managed bytes, external reference, and abandoned staging.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ori", help="path to the assembled Ori executable")
    binary = str(Path(parser.parse_args().ori).resolve(strict=True))
    with tempfile.TemporaryDirectory(prefix="ori-restore-") as tmp:
        check(binary, Path(tmp).resolve())
