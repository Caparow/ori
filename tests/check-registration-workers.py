#!/usr/bin/env python3
"""Saturate first-adoption capacity while public operations on another project proceed."""
from contextlib import ExitStack
from pathlib import Path
from hashlib import sha256
from support.static_snapshot import write
import json
from support.daemon import start_daemon
from support.harness import invoke
from support.registration import launch, pause_rename, wait_until
import sys
import tempfile


def check(binary, tmp):
    arm, entered, release, env = pause_rename(tmp, "first.bin", source=Path(__file__).parent/"support/pause-import.c")
    env["ORI_WORKERS"] = "1"
    received = tmp / "received"
    env["ORI_TEST_RECEIVED"] = str(received)
    known = tmp / "known"
    known.mkdir()
    project = tmp / "first"
    assets = project / "snapshot" / "files"
    assets.mkdir(parents=True)
    sample = bytes(range(256)) * 524
    for name in ("first.bin", "second.bin"):
        (assets / name).write_bytes(sample)
    queued = [tmp / f"queued-{n}" for n in range(6)]
    for target in queued:
        target.mkdir()
    with ExitStack() as stack:
        client = start_daemon(stack, binary, tmp / "registry", env)
        invoke(client, known, "project", "add")
        source = write(assets.parent, [], [(assets / name, "evidence/" + name, None)
                                          for name in ("first.bin", "second.bin")])
        for target in [project, *queued]:
            invoke(client, target, "project","add")
        arm.touch()
        children = []

        def queue(target):
            children.append(launch(stack, client + ["project", "import", source], target))

        def admitted():
            projects = []
            for file in received.iterdir():
                headers, _, body = file.read_bytes().partition(b"\r\n\r\n")
                if headers.startswith(b"POST /cli/project/import ") and body.endswith(b"}"):
                    projects.append(json.loads(body)["project"])
            return sorted(projects) == sorted(map(str, queued))

        try:
            queue(project)
            wait_until(entered.exists, "first immutable object did not reach publication")
            received.mkdir()
            for target in queued:
                queue(target)
            wait_until(admitted, "six queued imports did not reach the daemon")
            assert all(child.poll() is None for child in children)
            invoke(client, known, "project", "add")
            task = json.loads(invoke(client, known, "task", "add", "--type", "task", "--title", "Foreground",
                         "--desc", "Independent foreground operation", "--author", "writer", "--session", "queue", "--json"))
            record = json.loads(invoke(client, known, "task", "show", task["id"], "--json"))
            assert record["desc"] == "Independent foreground operation"
            assert all(child.poll() is None for child in children)
            assert all(not json.loads(invoke(client, target, "artifact", "list","--json"))["items"] for target in queued)
        finally:
            release.touch()
            results = [child.communicate(timeout=60) for child in children]
            for child, result in zip(children, results):
                assert child.returncode == 0, result

        assert set(json.loads(invoke(client, known, "project", "list", "--json"))["projects"]) == {str(p) for p in [known, project, *queued]}
        receipts = [json.loads(invoke(client, project, "artifact", "show", "--name", "evidence/" + name, "--json"))
                    for name in ("first.bin", "second.bin")]
        assert receipts[0]["sha256"] == receipts[1]["sha256"]
        assert receipts[0]["path"] != receipts[1]["path"]
        for receipt in receipts:
            assert receipt["sha256"] == sha256(sample).hexdigest()
            assert Path(receipt["path"]).read_bytes() == sample
        for name in ("first.bin", "second.bin"):
            assert (assets / name).read_bytes() == sample
        print("Six imports waited and completed. Independent foreground calls, "
              "identical bytes under separate names verified.")


if __name__ == "__main__":
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    with tempfile.TemporaryDirectory(prefix="ori-admission-") as directory:
        check(binary, Path(directory).resolve())
