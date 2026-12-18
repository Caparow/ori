#!/usr/bin/env python3
"""Exercise project snapshot, managed evidence retention, and relocation in an isolated daemon."""

import argparse
import base64
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import sqlite3
import subprocess
import tempfile


def digest(data):
    return hashlib.sha256(data).hexdigest()


def copy_snapshot(project, relocated):
    """The isolated fixture has one client and no concurrent writers or reclamation."""
    source = project / ".ori"
    target = relocated / ".ori"
    target.mkdir(parents=True)
    uri = (source / "ledger.db").as_uri() + "?mode=ro"
    with closing(sqlite3.connect(uri, uri=True)) as live:
        with closing(sqlite3.connect(target / "ledger.db")) as snapshot:
            live.backup(snapshot, pages=64)
            assert snapshot.execute("PRAGMA quick_check").fetchone() == ("ok",)
            rows = snapshot.execute(
                "SELECT DISTINCT location,size,sha256 FROM artifact_versions WHERE source='stored'"
            )
            copied = set()
            for relative, size, expected_digest in rows:
                parts = Path(relative).parts
                assert len(parts) == 3 and parts[0] == "storage" and parts[1] == expected_digest
                assert parts[2] not in (".", "..") and re.fullmatch(r"[a-f0-9]{64}", expected_digest)
                current = source
                for part in parts:
                    current = current / part
                    assert not current.is_symlink(), current
                destination = target / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                hasher = hashlib.sha256()
                with current.open("rb") as reader, destination.open("xb") as writer:
                    while block := reader.read(64 * 1024):
                        writer.write(block)
                        hasher.update(block)
                    assert writer.tell() == size
                assert hasher.hexdigest() == expected_digest
                copied.add(relative)
    return copied


def check(binary, directory):
    project = directory / "source"
    project.mkdir()
    relocated = directory / "relocated"
    home = directory / "home"
    env = dict(os.environ, ORI_HOME=str(home))
    daemon = subprocess.Popen(
        [binary, "--port", "0", "serve"], cwd=directory, env=env,
        stderr=subprocess.PIPE, text=True,
    )
    try:
        line = daemon.stderr.readline()
        match = re.search(r"127\.0\.0\.1:(\d+)/", line)
        assert match, line
        base = [binary, "--port", match[1]]

        def invoke(cwd, *args, expected_code=0):
            result = subprocess.run(base + list(args), cwd=cwd, env=env, text=True, capture_output=True)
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
        copied = copy_snapshot(project, relocated)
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
    finally:
        daemon.send_signal(signal.SIGINT)
        daemon.wait(timeout=15)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ori", help="path to the assembled Ori executable")
    binary = str(Path(parser.parse_args().ori).resolve(strict=True))
    with tempfile.TemporaryDirectory(prefix="ori-restore-") as tmp:
        check(binary, Path(tmp).resolve())
