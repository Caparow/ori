"""Verify public move identity, immutable evidence and cross-project collision handling."""
from contextlib import ExitStack
import base64
import json
import os
from pathlib import Path
import runpy
import sqlite3
import sys
import tempfile

support=runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
binary=sys.argv[1]
def add(client, project, kind, title, parent=None):
    args = {"parent": parent} if parent else {}
    return client.call("task_add", project, type=kind, title=title, desc=title,
                       author={"kind":"agent","agent":"executor","session":"transfer-test"}, **args)["id"]

def ids_after_move(result, source, destination):
    assert result["project"] == str(destination)
    return {row["source_id"]: row["destination_id"] for row in result["mapping"]
            if row["source_project"] == str(source) and row["destination_project"] == str(destination)}
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp).resolve()
    src,dst=root/"source",root/"dest"
    src.mkdir();dst.mkdir()
    with ExitStack() as stack:
        cli=support["start"](stack,binary,root/"home",os.environ)
        m=support["Mcp"](cli)
        for project in (src, dst):
            support["invoke"](cli,project,"project", "add")
        source_root=add(m,src,"task","Source")
        target_root=add(m,dst,"task","Target")
        source=add(m,src,"pull_request","Move branch",source_root)
        kid=add(m,src,"sub_task","Check transfers",source)
        questions = {}
        for p,a in ((dst,target_root),(src,source),(src,kid)):
            question=m.call("task_add",p,type="decision", parent=a, author={"kind":"agent","agent":"fixture","session":"setup"},title="Move?",options=["Yes","No"])
            proof=m.call("artifact_add",p,author={"kind":"owner"}, task=a,name="proof",filename="report.txt",bytes_base64=base64.b64encode(str(p).encode()).decode())
            questions[a] = question["id"]
            if a==source: old_rev=proof["revision"]
        m.call("task_update",src,author={"kind":"owner"}, task=kid,status="blocked",desc="Waiting for review")
        note={"kind":"agent","agent":"reviewer","session":"run-2"}
        m.call("task_note",src,task=kid,text="Preserve this note",author=note)
        for p,root_id in ((src,source_root),(dst,target_root)):
            m.call("flow_budget_adopt",p,author={"kind":"owner"}, task=root_id,used=0,cap=2)
        for p,owner in ((src,source),(dst,target_root)):
            m.call("flow_start",p,author={"kind":"owner"}, task=owner)
            m.call("flow_pass_reserve",p,author={"kind":"owner"}, task=owner,key="finished",assignment="Review "+p.name)
            m.call("flow_pass_finish",p,author={"kind":"owner"}, task=owner,key="finished",outcome="Done "+p.name)
            m.call("flow_close",p,author={"kind":"owner"}, task=owner,outcome="Done")
        before_events=[e["type"] for e in m.call("task_history",src,task=source)["events"]]
        transitions = ["created", "status"]
        def event_ids(project, task):
            events = m.call("timeline", project, task=task, event=transitions)["items"]
            assert [e["type"] for e in events] == ["status", "created"], events
            return [e["event_id"] for e in events]
        original_events = event_ids(src, kid)
        args={"author":{"kind":"owner"},"task":source,"parent":target_root,"to_project":str(dst),"request_key":"move-one"}
        original=Path(proof["path"])
        original.write_bytes(b"x"*len(str(src).encode()))
        m.call("task_move",src,**args,error="integrity_error")
        assert m.call("task_show",src,task=source)["parent"]==source_root
        original.write_text(str(src))
        reply=json.loads(support["invoke"](cli,src,"task","move",source,"--parent",target_root,"--to-project",str(dst),"--request-key","move-one","--json"))
        assert reply==m.call("task_move",src,**args),reply
        mapping=ids_after_move(reply,src,dst)
        assert set(mapping)=={source,kid,questions[source],questions[kid]},mapping
        target=mapping[source]
        assert event_ids(dst, mapping[kid]) == original_events
        moved_child=m.call("task_show",dst,task=mapping[kid])
        assert moved_child["parent"]==target and moved_child["status"]=="blocked"
        assert moved_child["notes"][0]["author"]==note
        assert [e["type"] for e in m.call("task_history",dst,task=target)["events"]]==["move"]+before_events
        assert m.call("task_show",dst,task=mapping[questions[source]])["title"]=="Move?"
        located=m.call("artifact_show",dst,task=target,name="proof",revision=old_rev)
        original.unlink()
        assert Path(located["path"]).read_text()==str(src) and Path(located["path"]).is_relative_to(dst)
        assert m.call("task_show",src,task=source,error="not_found")
        assert not list((src/".ori/tasks").glob("*/tasks.md"))
        assert not list((dst/".ori/tasks").glob("*/tasks.md"))
        with sqlite3.connect(dst/".ori/ledger.db") as db:
            passes=db.execute("select p.key,p.assignment,p.outcome,n.public_id from work_passes p join task_ids n on n.owner=p.owner order by p.assignment").fetchall()
            assert passes==[("finished","Review dest","Done dest",target_root),("finished","Review source","Done source",target)],passes
            assert not db.execute("""SELECT h.id FROM entry_status_history h
                LEFT JOIN work_events e ON e.id=h.source_event AND e.owner=h.entry_id
                WHERE e.id IS NULL""").fetchall()
            assert db.execute("select project from pass_budget_origin").fetchone()==(str(src),)
        for p in [src,dst]:
            with sqlite3.connect(p/".ori/ledger.db") as db:
                assert db.execute("pragma foreign_key_check").fetchall()==[]
    with ExitStack() as stack:
        cli=support["start"](stack,binary,root/"home",os.environ)
        assert support["Mcp"](cli).call("task_move",src,**args)==reply
    back={"author":{"kind":"owner"},"task":target,"parent":source_root,"to_project":str(src),"request_key":"move-back"}
    # Only the committed source-removal transaction advances this journal marker.
    with sqlite3.connect(dst/".ori/ledger.db") as db:
        db.execute("CREATE TRIGGER interrupt_move BEFORE UPDATE OF phase ON subtree_move "
                   "WHEN NEW.phase='removed' BEGIN SELECT RAISE(ABORT,'interrupted source removal'); END")
    with ExitStack() as stack:
        cli=support["start"](stack,binary,root/"home",os.environ)
        raw=support["Mcp"](cli).send("tools/call",{"name":"task_move","arguments":{"project":str(dst),**back}})
        assert raw.get("isError") and raw["structuredContent"]["code"] == "internal",raw
        with sqlite3.connect(src/".ori/ledger.db") as db:
            assert db.execute("SELECT phase FROM subtree_move").fetchall()==[("installed",)]
            assert db.execute("SELECT count(*) FROM subtree_move_receipts r JOIN subtree_move m "
                              "ON r.job=m.job AND r.result=m.result").fetchone()==(1,)
        with sqlite3.connect(root/"home/ledger.db") as db:
            assert db.execute("SELECT committed,done FROM subtree_moves WHERE request_key='move-back'").fetchone()==(0,0)
    with sqlite3.connect(dst/".ori/ledger.db") as db:
        db.execute("DROP TRIGGER interrupt_move")
    with ExitStack() as stack:
        cli=support["start"](stack,binary,root/"home",os.environ)
        m=support["Mcp"](cli)
        returned=m.call("task_move",dst,**back)
        assert returned==m.call("task_move",dst,**back)
        restored=ids_after_move(returned,dst,src)
        assert restored[target]!=source
        assert m.call("task_show",src,task=restored[mapping[kid]])["status"]=="blocked"
        assert not list((src/".ori/tasks").glob("*/tasks.md"))
        assert not list((dst/".ori/tasks").glob("*/tasks.md"))
        for recovery in ("keyless retry", "ordinary read", "ordinary write", "independent move"):
            fresh=add(m,dst,"task",recovery)
            independent=add(m,dst,"task","Independent move") if recovery == "independent move" else None
            move={"author":{"kind":"owner"},"task":fresh,"parent":source_root,"to_project":str(src)}
            with sqlite3.connect(dst/".ori/ledger.db") as db:
                db.execute("CREATE TRIGGER temporary_failure BEFORE UPDATE OF phase ON subtree_move "
                           "WHEN NEW.phase='removed' BEGIN SELECT RAISE(ABORT,'temporarily unavailable'); END")
            failure=m.send("tools/call",{"name":"task_move","arguments":{"project":str(dst),**move}})
            assert failure.get("isError") and failure["structuredContent"]["code"] == "internal",failure
            with sqlite3.connect(src/".ori/ledger.db") as db:
                receipt=json.loads(db.execute("SELECT result FROM subtree_move WHERE phase='installed'").fetchone()[0])
            with sqlite3.connect(dst/".ori/ledger.db") as db:
                db.execute("DROP TRIGGER temporary_failure")
            if recovery == "keyless retry":
                assert m.call("task_move",dst,**move) == receipt
            elif recovery == "ordinary write":
                assert add(m,src,"task","Write after interruption")
            elif recovery == "independent move":
                second=m.call("task_move",dst,author={"kind":"owner"}, task=independent,parent=source_root,to_project=str(src))
                assert independent in ids_after_move(second,dst,src)
            relocated=ids_after_move(receipt,dst,src)[fresh]
            assert m.call("task_show",src,task=relocated)["title"] == recovery
            assert m.call("task_show",dst,task=fresh,error="not_found")
            if recovery != "keyless retry":
                assert m.call("task_move",dst,**move) == receipt
    print("Cross-project move remapped IDs and preserved provenance, completed passes and evidence through interrupted source removal.")
