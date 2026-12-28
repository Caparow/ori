"""Verify the search corpus maintained by a real Ori HTTP daemon."""
from contextlib import ExitStack, closing
import json
from hashlib import sha256
import os
from pathlib import Path
from support.static_snapshot import write
import sqlite3
import sys
import tempfile
from functools import partial
from support.search import pdf, until

from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


eventually = partial(until, timeout=20, interval=.05)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
        root = Path(tmp).resolve()
        home, alpha, beta = (root / name for name in ("home", "alpha", "beta"))
        alpha.mkdir()
        beta.mkdir()
        legacy = beta / "snapshot" / "files"
        legacy.mkdir(parents=True)
        (legacy / "notes.txt").write_text("older unbound artifact")
        cli = start(stack, sys.argv[1], home, os.environ, "--search-vectors", "usearch")
        def call(project, *args):
            return invoke(cli, project, *args)
        for p in (alpha, beta):
            call(p, "project","add", "--key", "SYNC")
            if p==beta:
                call(p,"project","import",write(legacy.parent,[],[(legacy/"notes.txt","evidence/notes.txt",None)]))
            call(p, "task", "add", "--type", "task", "--author", "fixture", "--session", "setup", "--title", "Observe", "--desc", "Routine")
        call(alpha, "task", "add", "--type", "pull_request", "--parent", "SYNC-T-1", "--author", "fixture", "--session", "setup", "--title", "Ship release", "--desc", "Choose a protocol")
        call(alpha, "task", "add", "--type", "decision", "--parent", "SYNC-P-2", "--title", "Choose?", "--author", "fixture", "--session", "search")
        call(alpha, "task", "answer", "SYNC-Q-3", "--answer", "ECONNRESET", "--reason", "verified")
        call(beta, "task", "log", "SYNC-T-1", "trace ECONNRESET")
        artifact = beta / "report.txt"
        artifact.write_text("detail\n" * 82 + "ECONNRESET")
        call(beta, "artifact","add", "--task", "SYNC-T-1", "--name", "observation", str(artifact))
        linked = alpha / "handoff.json"
        linked.write_text('{"message":"earlier"}')
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "handoff", str(linked))
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "manual", "https://example.invalid/reference")
        for name, pages in [("memo", ["First", "PDFPageMarker"]), ("scan", [""])]:
            path = alpha / f"{name}.pdf"
            path.write_bytes(pdf(pages))
            call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", name, str(path))
        layout = alpha / "layout.pdf"
        layout.write_bytes(pdf([b"BT /F1 12 Tf 40 700 Td (First) Tj 32 0 Td (word) Tj 1 0 0 1 40 680 Tm (Second line) Tj 0 -20 Td 3 Tr (Hidden) Tj 0 -20 Td 2 Tr (Filled) Tj ET"]))
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "layout", str(layout))
        blank = alpha / "whitespace.txt"
        blank.write_text("\n")
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "blank", str(blank))
        invalid = alpha / "damaged.pdf"
        invalid.write_bytes(b"%PDF-1.4 incomplete")
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "damaged", str(invalid))
        big_pdf = alpha / "large.pdf"
        big_pdf.write_bytes(pdf(["Available text layer"], padding=65 * 1024 * 1024))
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "large PDF", str(big_pdf))
        with (alpha / "unknown.bin").open("wb") as f:
            f.truncate(512 * 1024 * 1024)
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "sparse", str(alpha / "unknown.bin"))
        large = alpha / "long.txt"
        crossing = "x" * 37 + "Ω" + "y" * 31
        large.write_bytes(b"prefix\n" * 150_000 + crossing.encode() + b"\n" + b"later data\n" * 400_000 + b"UniqueLastToken")
        call(alpha, "artifact", "link", "--task", "SYNC-T-1", "--name", "large", str(large))
        db = stack.enter_context(closing(sqlite3.connect(home / "search/corpus.db")))
        def rows(sql, *args):
            return db.execute(sql, args).fetchall()
        mcp = Mcp(cli)
        for table, removed in [("entries", {"label"}), ("entry_details", {"title"}),
                               ("sources", {"text","label","location"})]:
            assert not removed.intersection(r[1] for r in rows(f"PRAGMA table_info({table})"))
        db.execute("CREATE TEMP VIEW files AS SELECT s.*,m.artifact AS label FROM sources s JOIN search_parts m ON m.source_id=s.id WHERE s.part='file'")
        def hits():
            reply = mcp.send("tools/call", {"name":"search_query", "arguments":{
                "all":True,"mode":"exact","text":"ECONNRESET","verbose":True}})
            assert not reply.get("isError"),reply
            return [(h["project"],h["source_kind"],h["task_id"],h["line"]) for h in reply["structuredContent"]["items"]]
        result = eventually(hits, lambda r: len(r)==3, "three SQL and file hits")
        assert {(Path(p).name,k) for p,k,_,_ in result}=={("alpha","decision"),("beta","file"),("beta","log")}
        assert next(line for _,k,_,line in result if k=="file")==83
        assert all(task_id == ("SYNC-Q-3" if k == "decision" else "SYNC-T-1") for _,k,task_id,_ in result)
        assert rows("SELECT spool,byte_len FROM files WHERE label='observation'")==[("",artifact.stat().st_size)]
        def snapshot(label):
            name, = rows("SELECT spool FROM files WHERE label=?",label)[0]
            data=(home / "search/text" / name).read_bytes()
            assert name==sha256(data).hexdigest()+".txt"
            return data.decode()
        eventually(lambda:rows("SELECT state,byte_len FROM files WHERE label='blank' AND part='file'"),
                   lambda v:v==[("no_text",1)],"whitespace-only linked file")
        assert not rows("SELECT j.source_id FROM semantic_jobs j JOIN sources s ON s.id=j.source_id WHERE s.state NOT IN ('ready','indexing_text')")
        blank.write_text("Restored usable narrative")
        eventually(lambda:rows("SELECT s.digest FROM embeddings e JOIN files s ON s.id=e.source_id WHERE s.label='blank' AND s.part='file'"),
                   lambda v:v==[(sha256(b"Restored usable narrative").hexdigest(),)],"previously empty file receives a real semantic vector")
        def word(token):
            return rows("SELECT s.kind FROM words JOIN passages m ON m.id=words.rowid JOIN sources s ON s.id=m.source_id WHERE words MATCH ?",token)
        eventually(lambda: word("ECONNRESET"), lambda rows: len(rows)==3, "three word hits")
        assert len(word("ECONNRESET"))==3
        eventually(lambda:word("UniqueLastToken"),bool,"last token in large file")
        spool, state = rows("select spool,state from files where label='large' and part='file'")[0]
        assert state=="ready" and (home / "search/text" / spool).read_bytes()==large.read_bytes()
        for label, state in [("scan","no_text"),("sparse","unsupported"),("large PDF","ready"),("damaged","extraction_error")]:
            eventually(lambda:rows("select state from files where part='file' and label=?",label),lambda r:r==[(state,)],label)
        assert snapshot("layout")=="First word\nSecond line\nHidden\nFilled"
        assert snapshot("large PDF")=="Available text layer"
        pages, digest = rows("select pages,digest from files where label='memo'")[0]
        assert digest==sha256((alpha/"memo.pdf").read_bytes()).hexdigest()
        text=snapshot("memo")
        starts = json.loads(pages)
        assert text == "First\fPDFPageMarker" and starts == [0, len(b"First\f")], (text, starts)
        assert len(starts)==2 and b"PDFPageMarker" in text.encode()[starts[1]:]
        assert rows("select owner from files where digest=?",sha256(b"older unbound artifact").hexdigest())==[(0,)]
        assert rows("select disk_path from sources join search_parts on source_id=id where artifact='manual'")==[("",),("",)]
        eventually(lambda:rows("select partial from project_coverage where project=?",str(alpha)),lambda r:r==[(0,)],"completed source indexing")
        backup=large.with_suffix(".replacement")
        backup.write_bytes(large.read_bytes())
        fingerprint=rows("select fingerprint from files where label='large' and part='file'")[0][0]
        backup.replace(large)
        eventually(lambda:rows("select fingerprint,state from files where label='large' and part='file'"),lambda r:r[0][0]!=fingerprint and r[0][1]=="ready","identical large replacement")
        eventually(lambda: word("UniqueLastToken"), bool, "replacement indexed")
        assert word("UniqueLastToken")
        before = rows("select generation from projects where project=?",str(alpha))
        linked.write_text("late ECONNRESET")
        eventually(hits,lambda r:len(r)==4,"linked edit")
        assert rows("select generation from projects where project=?",str(alpha))==before
        linked.unlink()
        eventually(lambda:rows("select state from files where label='handoff' and part='file'"),lambda r:r==[("missing",)],"missing link")
        eventually(hits, lambda r: len(r)==3, "missing link removed")
        assert len(hits())==3
        call(alpha,"task","update","SYNC-T-1","--status","closed","--disposition","rejected","--desc","CancellationReason")
        eventually(lambda:rows("SELECT closed FROM entries WHERE project=? AND parent=0 AND kind='task'", str(alpha)),
                   lambda result: result == [(1,)], "indexed closed root")
        survivor = mcp.add_task(alpha, "Active", "ECONNRESET")
        active = eventually(lambda: json.loads(call(alpha, "search", "query", "ECONNRESET", "--mode", "exact", "--active-only", "--json")),
                            lambda result: result["items"] and not result["partial"], "active entry indexed")
        assert not any(hit.get("task") == "SYNC-Q-3" for hit in active["items"]), active
        assert [hit["task"] for hit in active["items"]] == [survivor], active
        eventually(lambda: word("CancellationReason"), bool, "updated description indexed")
        assert word("CancellationReason")
        print("Verified source identity, FTS, external file replacement/deletion, retained log, PDF pages, sparse binary and full large UTF-8.")
