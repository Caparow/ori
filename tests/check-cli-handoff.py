"""Round-trip a multi-chunk handoff and review ordered decisions through the human CLI."""
from contextlib import ExitStack
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from support.daemon import start_daemon as start


def check(binary, root):
    project = root / "project"
    project.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, root / "registry", os.environ)

        def invoke(*args, stdin=None, error=None):
            result = subprocess.run([*cli, *args], cwd=project, capture_output=True, input=stdin, timeout=20)
            if error:
                message = (result.stdout + result.stderr).decode()
                assert result.returncode and error in message, (args, message)
            else:
                assert result.returncode == 0, (args, result.stderr)
            return result.stdout.decode()

        invoke("project", "add")
        def add(kind, title, *parent):
            return json.loads(invoke("task", "add", "--type", kind, "--title", title, "--desc", title,
                              "--author", "coordinator", "--session", "handoff", *parent, "--json"))["id"]
        task = add("task", "Verify the handoff")
        scope = ("--task", task)
        assert "Verify the handoff" in invoke("task", "list")
        pr = add("pull_request", "Review the handoff", "--parent", task)
        finding = add("defect", "Nested finding", "--parent", pr)
        invoke("task", "show", "PROJECT-D-999", error="not_found")
        orphan = add("defect", "Project finding")
        nested = json.loads(invoke("task", "show", finding, "--json"))
        assert nested["parent"] == pr and nested["desc"] == "Nested finding"
        assert "Project finding" in invoke("task", "show", orphan)
        path = "reviews/verification.md"
        body = ("Measured αβ and checked the result.\r\n" * 15000).encode()
        receipt = json.loads(invoke("artifact", "add", "-", *scope, "--name", path, "--json", stdin=body))
        assert receipt["size"] == len(body) and receipt["sha256"] == sha256(body).hexdigest()
        revised = root / "revised.md"
        revised.write_bytes(body + b"Confirmed.\n")
        guard = str(receipt["revision"])
        invoke("artifact", "add", revised, *scope, "--name", path, "--if-revision", guard)
        invoke("artifact", "add", "-", *scope, "--name", path, "--if-revision", guard, stdin=b"stale", error="conflict")
        copy = root / "download.md"
        for flags in (("--versions",), ("--versions", "--limit", "1"), ("--versions", "--cursor", "x")):
            invoke("artifact", "save", path, *scope, "-o", copy, *flags, error="invalid_argument")
            assert not copy.exists()
        invoke("artifact", "save", path, *scope, "-o", copy)
        assert copy.read_bytes() == revised.read_bytes()
        copy.write_bytes(b"local edits")
        invoke("artifact", "save", path, *scope, "-o", copy, error="exists")
        assert copy.read_bytes() == b"local edits"

        for question in ["Publish the report?", "Keep the source data?"]:
            result = json.loads(invoke("task", "add", "--type", "decision", "--parent", task, "--title", question,
                            "--author", "fixture", "--session", "cli",
                            "--option", "Yes", "--option", "No", "--json"))
            result = invoke("task", "show", result["id"])
            assert question in result and "1. Yes (recommended)" in result and "2. No" in result
        first = invoke("task", "decisions", task, "--limit", "1")
        cursor = first.split("Next cursor: ", 1)[1].strip()
        second = invoke("task", "decisions", task, "--limit", "1", "--cursor", cursor)
        assert "Publish the report?" in first and "Keep the source data?" not in first
        assert "Keep the source data?" in second and "Publish the report?" not in second
        assert "Next cursor:" not in second

        invoke("flow", "budget", "adopt", *scope, "--used", "0", "--cap", "1")
        invoke("flow", "start", *scope)
        invoke("flow", "pass", "reserve", task, "--key", "proof", "--assignment", "Review verification.md")
        invoke("flow", "pass", "assert-idle", *scope, error="open_passes")
        assert "Review verification.md" in invoke("flow", "status", *scope)
        invoke("flow", "pass", "finish", task, "--key", "proof", "--outcome", "Reviewed exact bytes", "--request-key", "finish")
        invoke("flow", "pass", "finish", task, "--key", "proof", "--outcome", "Reviewed exact bytes", "--request-key", "finish")
        invoke("flow", "pass", "finish", task, "--key", "proof", "--outcome", "Conflicting result", error="conflict")
        invoke("flow", "pass", "assert-idle", *scope)
        invoke("flow", "pass", "reserve", task, "--key", "second", "--assignment", "Repeat review", error="budget_exhausted")
        history=json.loads(invoke("task","history",task,"--json"))["events"]
        assert sum(e.get("outcome")=="Reviewed exact bytes" for e in history)==1
        assert not (project/".ori/tasks/HANDOFF-01/log.md").exists()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-cli-handoff-") as tmp:
        check(str(Path(sys.argv[1]).resolve(strict=True)), Path(tmp).resolve())
    print("Multi-chunk stdin, guarded file updates, no-clobber downloads and paginated human decision output passed.")
