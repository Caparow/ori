"""Read revision-pinned text from indexed SQL, file, PDF and URL matches through CLI and HTTP MCP."""
from base64 import b64encode
from contextlib import ExitStack, closing
from hashlib import sha256
import json
import os
import sqlite3
import time
from pathlib import Path
from support.static_snapshot import write
import sys
import tempfile

from support.daemon import start_daemon as start
from support.harness import Mcp, mcp_content, invoke as call
from support.search import pdf, until


def check(binary, root):
    alpha, beta = root / "alpha", root / "beta"
    legacy = alpha / "snapshot/files/loose.txt"
    legacy.parent.mkdir(parents=True)
    legacy.write_text("before\nLegacyReadMarker\n")
    beta.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        mcp = Mcp(cli)
        invoke = lambda *cmd: call(cli, alpha, *cmd)
        for p in (alpha, beta):
            call(cli, p, "project", "add")
        invoke("project","import",write(legacy.parent.parent,[],[(legacy,"evidence/loose.txt",None)]))
        task = mcp.add_task(alpha, "Read task", "EntryReadMarker")
        question = mcp.call("task_add",alpha,type="decision", parent=task, author={"kind":"agent","agent":"fixture","session":"setup"},title="DecisionReadMarker",options=["First","Second"])
        mcp.call("task_log",alpha,task=task,author={"kind":"owner"},text="EventReadMarker")
        raw_pdf = pdf(["First page","PageTwoReadMarker"])
        report=mcp.call("artifact_add",alpha,author={"kind":"owner"}, task=task,name="Report",filename="report.pdf",bytes_base64=b64encode(raw_pdf).decode())
        linked = alpha / "log.txt"
        linked.write_text("q" * (2 * 1024 * 1024) + "\nβ😀FileReadMarker tail")
        mcp.call("artifact_link",alpha,author={"kind":"owner"}, task=task,name="Linked",location=str(linked))
        mcp.call("artifact_link",alpha,author={"kind":"owner"}, task=task,name="URL",location="https://example.invalid/URLReadMarker")
        def hit(token):
            def query():
                return mcp.call("search_query",alpha,text=token,mode="exact",verbose=True)
            return until(query,lambda v: v["items"] and not v["partial"])["items"][0]
        def args(h,offset=None,limit=4096):
            return {"hit":h["hit"],"offset":h["start_byte"] if offset is None else offset,"limit":limit}
        def reject(p,values):
            reply=mcp.send("tools/call",{"name":"search_read","arguments":{"project":str(p),**values}})
            assert reply.get("isError"), reply
            return mcp_content(reply)["code"]
        markers=["LegacyReadMarker","EntryReadMarker","DecisionReadMarker","EventReadMarker","PageTwoReadMarker","FileReadMarker","URLReadMarker"]
        hits={}
        for marker in markers:
            h=hits[marker]=hit(marker)
            reply=mcp.send("tools/call",{"name":"search_read","arguments":{"project":str(alpha),**args(h)}})
            assert not reply.get("isError"),(marker,h,reply)
            page=reply["structuredContent"]
            assert page["source_family"]==h["source_family"], (h,page)
            assert page["text"].startswith(marker) and page["task_id"]==h["task_id"] and page["location"]==h["location"],(h,page)
            assert page["digest"]==h["digest"] and page["revision"]==h["revision"] and page["offset"]==h["start_byte"]
        assert hits["LegacyReadMarker"]["task_id"] is None and hits["LegacyReadMarker"]["line"]==2
        assert hits["PageTwoReadMarker"]["source"] == "stored"
        assert hits["FileReadMarker"]["source"] == hits["URLReadMarker"]["source"] == "linked"
        assert "source" not in hits["EntryReadMarker"]
        assert hits["PageTwoReadMarker"]["page"]==2 and hits["URLReadMarker"]["source_kind"]=="artifact"
        h=hits["FileReadMarker"]
        offset=h["start_byte"]-len("β😀".encode())
        one=mcp.call("search_read",alpha,**args(h,offset,4))
        assert one["text"]=="β" and one["next_offset"]==offset+2 and one["total_bytes"]==linked.stat().st_size
        two=json.loads(invoke("search","read",h["hit"],"--json","--offset",str(one["next_offset"]),"--limit","4"))
        assert two["text"]=="😀" and two["next_offset"]==h["start_byte"]
        eof=mcp.call("search_read",alpha,**args(h,one["total_bytes"]))
        assert eof["text"]=="" and eof["next_offset"] is None
        assert "invalid_argument" == reject(alpha,args(h,offset+1))
        assert "not_found" == reject(beta,args(h))
        assert "cursor_invalid" == reject(alpha,{**args(h),"hit":"discarded"})
        content = b"ManagedMarker " + b"w" * (1024 * 1024)
        incoming = root / "large.txt"
        incoming.write_bytes(content)
        managed = json.loads(invoke("artifact", "add", "--task", task, "--name", "Text", str(incoming), "--json"))
        pinned = hit("ManagedMarker")
        path = Path(managed["path"])
        assert mcp.call("search_read", alpha, **args(pinned, 0, 13))["text"] == "ManagedMarker"
        assert mcp.call("search_read", alpha, **args(pinned,len(content)-2,1))["text"] == "w"
        with closing(sqlite3.connect(root/"home/search/corpus.db",timeout=10)) as index:
            def state():
                return index.execute("SELECT state,fingerprint,spool,digest,byte_len FROM sources WHERE id=?",
                                     (pinned["source_id"],)).fetchone()
            before = state()
            digest = sha256(content).hexdigest()
            assert before[2:] == ("",digest,len(content))
            assert not (root/"home/search/text"/(digest+".txt")).exists()
            until(lambda: index.execute("SELECT count(*) FROM substring_jobs").fetchone()[0],
                             lambda count: count == 0)
            version = index.execute("PRAGMA data_version").fetchone()
            time.sleep(3.5)
            assert index.execute("PRAGMA data_version").fetchone() == version
            replacement = root / "replacement"
            replacement.write_bytes(content)
            replacement.replace(path)
            until(state, lambda row: row[0]=="ready" and row[1]!=before[1])
            assert "conflict" == reject(alpha,args(pinned,0,13))
            current = hit("ManagedMarker")
            assert current["hit"] != pinned["hit"]
            replacement.write_bytes(b"ModifiedBytes " + content[14:])
            index.execute("BEGIN IMMEDIATE")
            try:
                replacement.replace(path)
                assert "conflict" == reject(alpha,args(current,0,13))
            finally:
                index.rollback()
            until(state, lambda row: row[0]=="integrity_error")
            assert "not_found" == reject(alpha,args(current,0,13))
            replacement.write_bytes(content)
            replacement.replace(path)
            hit("ManagedMarker")
        with closing(sqlite3.connect(root/"home/search/corpus.db",timeout=10)) as index:
            linked_id = hits["FileReadMarker"]["source_id"]
            spool, = index.execute("SELECT spool FROM sources WHERE id=?", (linked_id,)).fetchone()
            snapshot = root/"home/search/text"/spool
            mcp.add_task(beta, "Secondary", "FileReadMarker")
            until(lambda: mcp.call("search_query", beta, text="FileReadMarker"),
                             lambda page: page["items"] and not page["partial"])
            for remove in (True, False):
                index.execute("BEGIN IMMEDIATE")
                if remove:
                    snapshot.unlink()
                else:
                    snapshot.write_bytes(b"short")
                response = mcp.send("tools/call", {"name":"search_query", "arguments":{
                    "all":True,"text":"FileReadMarker","mode":"exact"}})["structuredContent"]
                assert response["partial"] and [item["project"] for item in response["items"]]==[str(beta)],response
                index.commit()
                assert hit("FileReadMarker")["hit"] == hits["FileReadMarker"]["hit"]
                assert snapshot.read_bytes()==linked.read_bytes()
            owner = mcp.add_task(alpha, "Original", "Fixture")
            mcp.call("task_update", alpha, author={"kind":"owner"}, task=owner, status="blocked", reason="Waiting")
            hit("Original")
            index.execute("BEGIN IMMEDIATE")
            mcp.call("task_update", alpha, author={"kind":"owner"}, task=owner, status="paused", reason="Pending")
            mcp.call("task_update", alpha, author={"kind":"owner"}, task=owner, title="Renamed")
            for mode in ("exact","regex","words","ranked"):
                result=mcp.call("search_query",alpha,text="blocked",mode=mode,history=False,
                                status=["blocked"],field=["status"],verbose=True)
                assert result["partial"] and not result["items"], result
            index.commit()
            hit("Renamed")
        old=hits["DecisionReadMarker"]
        with closing(sqlite3.connect(root/"home/search/corpus.db",timeout=10)) as index:
            index.execute("BEGIN IMMEDIATE")
            for i in range(164):
                mcp.call("task_log",alpha,task=task,author={"kind":"owner"},text=f"Batch {i} "+("evidence "*650))
            mcp.call("task_update",alpha,author={"kind":"owner"}, task=question["id"],title="Replacement question")
            index.commit()
            deadline=time.monotonic()+30
            while time.monotonic()<deadline:
                assert "conflict" == reject(alpha,args(old))
                status,seq,target,rev=index.execute("SELECT p.state,p.seq,p.target,s.revision FROM projects p JOIN sources s USING(project) WHERE s.id=?",[old["source_id"]]).fetchone()
                if status=="ready" and seq==target and rev!=old["revision"]:
                    break
                time.sleep(.005)
            else:
                raise AssertionError("updated source did not converge")
        Path(report["path"]).unlink()
        unavailable=reject(alpha,args(hits["PageTwoReadMarker"]))
        assert unavailable in ("conflict","not_found"),unavailable
        result=until(
            lambda: mcp.call("search_query",alpha,text="PageTwoReadMarker",mode="exact",verbose=True),
            lambda r: not r["partial"] and r["coverage"][0]["states"].get("missing")==1)
        assert result["items"]==[] and result["coverage"][0]["unavailable_count"]==1,result
        linked.write_text("Other version")
        assert "conflict" == reject(alpha,args(h))
        now=hit("Other version")
        linked.unlink()
        missing=reject(alpha,args(now))
        assert missing in ("conflict","not_found"),missing
    with closing(sqlite3.connect(root/"home/search/corpus.db")) as index:
        index.execute("UPDATE sources SET state='indexing_text',indexed_bytes=0 WHERE id=?", (pinned["source_id"],))
        index.execute("DELETE FROM passages WHERE source_id=?", (pinned["source_id"],))
        index.execute("DELETE FROM substring_chunks WHERE source_id=?", (pinned["source_id"],))
        index.execute("INSERT OR IGNORE INTO substring_jobs(source_id) VALUES(?)", (pinned["source_id"],))
        index.commit()
    hidden=root/"offline"
    alpha.rename(hidden)
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        mcp = Mcp(cli)
        task = mcp.add_task(beta, "Available", "Fixture")
        secondary = beta/"secondary.txt"
        secondary.write_text("AvailableFileMarker")
        mcp.call("artifact_link",beta,author={"kind":"owner"}, task=task,name="Linked",location=str(secondary))
        until(lambda: mcp.call("search_query",beta,text="AvailableFileMarker",mode="exact"),
                         lambda result: result["items"] and not result["partial"])
        hidden.rename(alpha)
        hit("ManagedMarker")
    print("Verified SQL, imported and linked files, PDF pages, URL metadata, UTF-8 ranges, stale and foreign sources.")


if __name__=="__main__":
    with tempfile.TemporaryDirectory(prefix="ori-source-read-") as directory:
        check(str(Path(sys.argv[1]).resolve()),Path(directory).resolve())
