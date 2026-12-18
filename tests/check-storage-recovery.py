"""Exercise artifact upload replay and SQLite restore through a private Ori daemon."""
import base64
from contextlib import ExitStack, closing
from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest

from support.daemon import start_daemon as start
binary = str(Path(sys.argv.pop(1)).resolve(strict=True))
payload = b"durable upload bytes"

def task_fields(title, desc, **fields):
    return dict(type="task", title=title, desc=desc, author={"kind":"agent","agent":"storage-test","session":"fixture"}, **fields)


class Storage(unittest.TestCase):
    def setUp(self):
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        self.root = Path(self.stack.enter_context(tempfile.TemporaryDirectory())).resolve()
        self.project = self.root / "project"
        self.project.mkdir()
        self.service = ExitStack()
        self.addCleanup(self.service.close)
        self.restart()
        self.cli("project", "add")

    def restart(self, home="registry"):
        self.service.close()
        self.command = start(self.service, binary, self.root / home, os.environ)

    def cli(self, *args, fails=False, project=None):
        res = subprocess.run(self.command + list(map(str, args)), cwd=project or self.project,
                             capture_output=True, text=True, timeout=20)
        self.assertEqual(res.returncode != 0, fails, (args, res.stdout, res.stderr))
        try:
            return json.loads(res.stdout)
        except ValueError:
            return res.stderr.strip() if fails else res.stdout.strip()

    def op(self, tool, params=None, **kwargs):
        return self.cli("mcp", "call", tool, json.dumps({"project": str(kwargs.get("project", self.project)), **(params or {})}), **kwargs)

    def backup(self, path):
        with closing(sqlite3.connect(self.project / ".ori/ledger.db")) as source:
            with closing(sqlite3.connect(path)) as dest:
                source.backup(dest)

    def chunk(self, handle, data=payload, offset=0, **kwargs):
        return self.op("artifact_upload_chunk", {
            "upload": handle, "offset": offset, "sha256": sha256(data).hexdigest(),
            "bytes_base64": base64.b64encode(data).decode(),
        }, **kwargs)

    def test_relocated_receipts_and_unfinished_handles(self):
        add = task_fields("Relocate", "Retain canonical scope", request_key="add")
        first = self.op("task_add", add)
        moved = self.root / "moved"
        storage = moved / ".ori"
        storage.mkdir(parents=True)
        begin = {"name": "draft", "filename": "draft.bin", "request_key": "begin"}
        handle = self.op("artifact_upload_begin", begin)["upload"]
        self.chunk(handle)
        self.backup(storage / "ledger.db")
        self.restart()
        self.assertEqual(self.chunk(handle)["next_offset"], len(payload))
        self.assertEqual(self.chunk(handle, offset=len(payload))["next_offset"], 2 * len(payload))
        with closing(sqlite3.connect(storage / "ledger.db")) as db:
            original = db.execute("SELECT project,generation FROM project_state").fetchone()
            db.execute("CREATE TRIGGER interrupt BEFORE UPDATE OF project ON project_state "
                       "BEGIN SELECT RAISE(ABORT,'relocation interrupted'); END")
        self.assertIn("internal:", self.cli("project", "add", project=moved, fails=True))
        with closing(sqlite3.connect(storage / "ledger.db")) as db:
            self.assertEqual(db.execute("SELECT project,generation FROM project_state").fetchone(), original)
            self.assertEqual(db.execute("SELECT next_offset FROM artifact_uploads WHERE upload=?", (handle,)).fetchone(),
                             (len(payload),))
            self.assertEqual(db.execute("SELECT count(*) FROM native_receipts WHERE key='begin'").fetchone(), (1,))
            db.execute("DROP TRIGGER interrupt")
        self.cli("project", "add", project=moved)
        reply = self.op("task_add", add, project=moved)
        self.assertEqual((reply["project"], reply["revision"]), (str(moved), first["revision"]))
        self.assertIn("not_found", self.chunk(handle, project=moved, fails=True))
        new = self.op("artifact_upload_begin", begin, project=moved)["upload"]
        self.assertNotEqual(new, handle)
        self.assertEqual(self.op("artifact_upload_begin", begin, project=moved)["upload"], new)
        self.assertEqual(self.chunk(new, project=moved)["next_offset"], len(payload))

    def test_same_path_resume_depends_on_staging_bytes(self):
        begin = {"name": "unfinished", "filename": "file.bin", "request_key": "begin"}
        handle = self.op("artifact_upload_begin", begin)["upload"]
        self.chunk(handle)
        saved = self.root / "upload-snapshot.db"
        self.backup(saved)
        self.restart("second-registry")
        self.cli("project", "add")
        self.assertEqual(self.op("artifact_upload_begin", begin)["upload"], handle)
        self.assertEqual(self.chunk(handle, offset=len(payload))["next_offset"], 2 * len(payload))
        self.service.close()
        base = self.project / ".ori"
        base.rename(self.root / "prior-tree")
        base.mkdir()
        saved.rename(base / "ledger.db")
        self.restart()
        self.cli("project", "add")
        new = self.op("artifact_upload_begin", begin)["upload"]
        self.assertNotEqual(new, handle)
        self.assertEqual(self.chunk(new)["next_offset"], len(payload))

    def test_relocated_backup_requires_managed_evidence(self):
        source = self.root / "approved.bin"
        source.write_bytes(payload)
        saved = self.cli("artifact", "add", "--name", "proof", source, "--json")
        moved = self.root / "copy"
        base = moved / ".ori"
        base.mkdir(parents=True)
        self.backup(base / "ledger.db")
        self.cli("project", "add", project=moved, fails=True)
        obj = base / saved["storage_key"]
        obj.parent.mkdir(parents=True, exist_ok=True)
        obj.write_bytes(source.read_bytes())
        self.cli("project", "add", project=moved)
        self.assertEqual(Path(self.cli("artifact", "show", "--name", "proof", "--json", project=moved)["path"]), obj)

    def test_short_stage_rollback_and_registration_replay(self):
        base = self.project / ".ori"
        staging = base / "storage/.staging"
        starts = {name: dict(name=name, filename=name, request_key=name)
                  for name in ("short", "empty", "done")}
        ids = {name: self.op("artifact_upload_begin", begin)["upload"]
               for name, begin in starts.items()}
        short, done = ids["short"], ids["done"]
        self.chunk(short)
        self.chunk(done)
        finish = dict(author={"kind":"owner"}, upload=done, size=len(payload), sha256=sha256(payload).hexdigest())
        receipt = self.op("artifact_upload_finish", finish)
        self.service.close()
        (staging / short).write_bytes(payload[:-1])
        (staging / done).write_bytes(payload)

        def counts(db):
            return [db.execute(f"SELECT count(*) FROM {table} WHERE upload=?", (short,)).fetchone()[0]
                    for table in ("artifact_uploads", "artifact_upload_chunks", "artifact_pending_hash")]

        with closing(sqlite3.connect(base / "ledger.db")) as db, db:
            db.execute("INSERT INTO artifact_pending_hash VALUES(?,0,?)", (short, sha256(payload).hexdigest()))
            db.execute("CREATE TRIGGER interrupt BEFORE DELETE ON native_receipts "
                       "WHEN OLD.key='short' BEGIN SELECT RAISE(ABORT,'recovery interrupted'); END")
        self.restart("rollback")
        self.assertIn("internal:", self.cli("project", "add", fails=True))
        self.assertEqual((staging / short).read_bytes(), payload[:-1])
        self.assertTrue((staging / done).exists())
        with closing(sqlite3.connect(base / "ledger.db")) as db, db:
            self.assertEqual(counts(db), [1, 1, 1])
            self.assertEqual(db.execute("SELECT count(*) FROM native_receipts WHERE key='short'").fetchone(), (1,))
            db.execute("DROP TRIGGER interrupt")
        for registry in ("retry", "again"):
            self.restart(registry)
            self.cli("project", "add")
            self.assertFalse((staging / short).exists())
            self.assertFalse((staging / done).exists())
            with closing(sqlite3.connect(base / "ledger.db")) as db:
                self.assertEqual(counts(db), [0, 0, 0])
            for name in ("empty", "done"):
                self.assertEqual(self.op("artifact_upload_begin", starts[name])["upload"], ids[name])
            self.assertEqual(self.op("artifact_upload_status", {"upload": ids["empty"]})["next_offset"], 0)
            self.assertEqual(self.op("artifact_upload_finish", finish), receipt)
        self.assertNotEqual(self.op("artifact_upload_begin", starts["short"])["upload"], short)

    def test_restored_snapshot_preserves_owner_files(self):
        add = self.op("task_add", task_fields("Snapshot task", "Restore this text"))
        base = self.project / ".ori"
        saved = self.root / "snapshot.db"
        self.backup(saved)
        self.op("task_update", {"author":{"kind":"owner"}, "task": add["id"], "title": "After snapshot"})
        self.service.close()
        base.rename(self.root / "previous")
        base.mkdir()
        saved.rename(base / "ledger.db")
        owner_file = base / "index.html"
        owner_file.write_bytes(b"Owner page")
        for registry in ("registry", "fresh"):
            self.restart(registry)
            self.cli("project", "add")
            self.assertEqual(self.op("task_show", {"task": add["id"]})["title"], add["title"])
            self.assertEqual(owner_file.read_bytes(), b"Owner page")
            self.service.close()


if __name__ == "__main__":
    unittest.main()
