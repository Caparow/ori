"""Verify public move identity, immutable evidence and cross-project collision handling."""
from contextlib import ExitStack, closing
import base64
from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import sys
import tempfile

from support.daemon import start_daemon as start
from support.harness import ids_after_move, Mcp, invoke
binary=sys.argv[1]
def add(client, project, kind, title, parent=None):
    args = {"parent": parent} if parent else {}
    return client.call("task_add", project, type=kind, title=title, desc=title,
                       author={"kind":"agent","agent":"executor","session":"transfer-test"}, **args)["id"]

def upload_replacement(api, src, dst):
    author = {"kind": "owner"}
    original = add(api, src, "task", "Replace after transfer")
    info = api.call("artifact_add", src, name="file", task=original, author=author, bytes_base64="YQ==")
    result = api.call("task_move", src, task=original, root=True, author=author, to_project=str(dst))
    task = ids_after_move(result, src, dst)[original]
    with closing(sqlite3.connect(dst / ".ori/ledger.db")) as db, db:
        assert db.execute("SELECT count(*) FROM artifact_move_ids WHERE number=? AND revision<>number",
                          (info["revision"],)).fetchone()[0]

    def upload(data):
        receipt = api.call("artifact_upload_begin", dst, task=task, name="file", if_revision=info["revision"])
        handle = receipt["upload"]
        digest = sha256(data).hexdigest()
        api.call("artifact_upload_chunk", dst, upload=handle, offset=0, sha256=digest,
                 bytes_base64=base64.b64encode(data).decode())
        return dict(upload=handle, sha256=digest, size=len(data), author=author)

    first, second, winner = upload(b"first"), upload(b"second"), upload(b"winner")
    move = dict(task=task, root=True, author=author, to_project=str(src))
    api.call("task_move", dst, **move, error="conflict")
    stages = dst / ".ori/storage/.staging"
    obstructed = stages / second["upload"]
    saved = stages / "saved"
    obstructed.rename(saved)
    obstructed.mkdir()
    receipt = api.call("artifact_upload_finish", dst, **winner)
    obstructed.rmdir()
    saved.rename(obstructed)
    finish_reply = api.call("artifact_upload_finish", dst, **winner)
    assert finish_reply == receipt
    api.call("artifact_upload_finish", dst, **first, error="conflict")
    api.call("artifact_upload_status", dst, upload=second["upload"], error="conflict")
    result = api.call("task_move", dst, **move)
    for part in (first, second, winner):
        assert not (stages / part["upload"]).exists()
    moved = ids_after_move(result, dst, src)[task]
    pin = api.call("artifact_show", src, task=moved, name="file", revision=receipt["revision"])
    assert pin["sha256"] == winner["sha256"] and pin["author"] == author and pin["recorded_at"]


def budget_moves(api, src, dst):
    def write(tool, task, project=src, **args):
        return api.call(tool, project, task=task, author={"kind": "owner"}, **args)

    def state(project):
        with closing(sqlite3.connect(project / ".ori/ledger.db")) as db, db:
            assert not db.execute("PRAGMA foreign_key_check").fetchall()
            return (db.execute("SELECT * FROM project_state").fetchall(),
                    db.execute("SELECT id,parent,revision FROM work_nodes ORDER BY id").fetchall(),
                    db.execute("SELECT job,result FROM subtree_move_receipts ORDER BY job").fetchall())

    def refused(task, **args):
        before = state(src), state(dst)
        write("task_move", task, error="conflict", to_project=str(dst), **args)
        assert (state(src), state(dst)) == before

    root = add(api, src, "task", "Archive")
    child = add(api, src, "sub_task", "Cannot leave archive", root)
    write("task_archive", root, archive_disposition="cancelled")
    for task in (root, child):
        refused(task, root=True)

    root = add(api, src, "task", "Budget")
    child = add(api, src, "sub_task", "Issuer", root)
    other = add(api, src, "task", "Other budget")
    parent = add(api, dst, "task", "Destination")
    for task, cap in ((root, 3), (other, 5)):
        write("flow_budget_adopt", task, used=0, cap=cap)
        write("flow_start", task)
    write("flow_start", child)
    write("flow_pass_reserve", child, key="review", assignment="Review")
    refused(child, root=True)
    refused(root, parent=parent)
    move_reply = write("task_move", root, root=True)
    assert move_reply["id"] == root
    result = write("task_move", root, root=True, to_project=str(dst))
    moved = ids_after_move(result, src, dst)
    assert set(moved) == {root, child}
    write("flow_pause", moved[child], dst, checkpoint="Inspect")
    previous = api.call("task_history", dst, task=moved[child])["events"][0]["previous"]
    assert previous["address"] == moved[child] and previous["open_passes"] == []
    finish_reply = write("flow_pass_finish", moved[child], dst, key="review", outcome="Done")
    assert finish_reply["used"] == 1
    write("flow_resume", moved[child], dst)
    previous = api.call("task_history", dst, task=moved[child])["events"][0]["previous"]
    assert previous["state"] == "paused" and previous["open_passes"][0]["key"] == "review"
    assert api.call("flow_status", dst, task=moved[child])["open_passes"] == []

    returned = write("task_move", moved[root], dst, root=True, to_project=str(src))
    back = ids_after_move(returned, dst, src)
    root, child = back[moved[root]], back[moved[child]]
    write("task_move", root, parent=other)
    def listed():
        return next(r for r in api.call("flow_list", src)["items"] if r["task_id"] == root)
    assert listed()["budget_root"] == other and listed().get("budget") is None
    assert api.call("flow_status", src, task=root)["budget"]["cap"] == 5
    write("task_move", root, root=True)
    assert listed()["budget"]["cap"] == 3
    write("task_move", child, parent=other)
    args = dict(root=True, to_project=str(dst), request_key="departing-budget")
    receipt = write("task_move", root, **args)
    move_reply = write("task_move", root, **args)
    assert receipt == move_reply
    assert api.call("flow_status", dst, task=receipt["id"])["budget"]["used"] == 1
    write("flow_pass_reserve", receipt["id"], dst, key="review", assignment="Again", error="conflict")
    with closing(sqlite3.connect(src / ".ori/ledger.db")) as db, db:
        assert db.execute("""SELECT t.public_id,p.budget,p.assignment,p.outcome,o.project
            FROM work_passes p JOIN task_ids t ON t.owner=p.owner
            JOIN pass_budget_origin o ON o.pass=p.rowid WHERE p.key='review'""").fetchall() == [
                (child, None, "Review", "Done", str(src))]
    for project in (src, dst):
        state(project)


def move_evidence(api, src, dst):
    task = add(api, src, "task", "Linked evidence")
    owner = {"kind": "owner"}
    proof = src / "proof.txt"
    proof.write_text("Evidence")
    version = api.call("artifact_link", src, task=task, author=owner, name="proof", location=proof.name)["revision"]
    api.call("task_log", src, task=task, text="Reviewed", author=owner, artifact="proof")
    finding = api.add_task(src, "Finding", "Details", kind="defect", parent=task,
                           affected=task, artifact_owner=task, artifact="proof")
    for source, destination in ((src, dst), (dst, src)):
        result = api.call("task_move", source, author=owner, task=task, root=True, to_project=str(destination))
        mapping = ids_after_move(result, source, destination)
        task, finding = mapping[task], mapping[finding]
        shown = api.call("artifact_show", destination, task=task, name="proof", revision=version)
        detail = api.call("task_show", destination, task=finding)
        assert detail["affected"] == task
        events = api.call("task_history", destination, task=task)["events"]
        log = next(event for event in events if event["type"] == "log")
        assert shown["location"] == str(proof) and Path(shown["path"]).read_text() == "Evidence"
        for pin in (log["artifact"], detail["artifact"]):
            for field in ("project", "task_id", "revision", "location", "path"):
                assert pin[field] == shown[field], (field, pin, shown)


with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp).resolve()
    src,dst=root/"source",root/"dest"
    src.mkdir();dst.mkdir()
    with ExitStack() as stack:
        cli=start(stack,binary,root/"home",os.environ)
        m=Mcp(cli)
        for project in (src, dst):
            invoke(cli,project,"project", "add")
        source_root=add(m,src,"task","Source")
        target_root=add(m,dst,"task","Target")
        source=add(m,src,"pull_request","Move branch",source_root)
        kid=add(m,src,"sub_task","Check transfers",source)
        questions = {}
        proofs = {}
        for p,a in ((dst,target_root),(src,source),(src,kid)):
            question=m.call("task_add",p,type="decision", parent=a, author={"kind":"agent","agent":"fixture","session":"setup"},title="Move?",options=["Yes","No"])
            content = str(p) if a != kid else f"{p}/{a}"
            proof=m.call("artifact_add",p,author={"kind":"owner"}, task=a,name="proof",filename="report.txt",bytes_base64=base64.b64encode(content.encode()).decode())
            proofs[p, a] = proof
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
        original=Path(proofs[src, source]["path"])
        original.write_bytes(b"x"*len(str(src).encode()))
        m.call("task_move",src,**args,error="integrity_error")
        assert m.call("task_show",src,task=source)["parent"]==source_root
        original.write_text(str(src))
        reply=json.loads(invoke(cli,src,"task","move",source,"--parent",target_root,"--to-project",str(dst),"--request-key","move-one","--json"))
        move_reply = m.call("task_move",src,**args)
        assert reply==move_reply,reply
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
        Path(proofs[src, kid]["path"]).unlink()
        assert Path(located["path"]).read_text()==str(src) and Path(located["path"]).is_relative_to(dst)
        child_proof = m.call("artifact_show", dst, task=mapping[kid], name="proof", revision=proofs[src, kid]["revision"])
        child_path = Path(child_proof["path"])
        assert child_path.is_relative_to(dst) and child_path.read_text() == f"{src}/{kid}"
        assert m.call("task_show",src,task=source,error="not_found")
        assert not list((src/".ori/tasks").glob("*/tasks.md"))
        assert not list((dst/".ori/tasks").glob("*/tasks.md"))
        with closing(sqlite3.connect(dst/".ori/ledger.db")) as db, db:
            passes=db.execute("select p.key,p.assignment,p.outcome,n.public_id from work_passes p join task_ids n on n.owner=p.owner order by p.assignment").fetchall()
            assert passes==[("finished","Review dest","Done dest",target_root),("finished","Review source","Done source",target)],passes
            assert not db.execute("""SELECT h.id FROM entry_status_history h
                LEFT JOIN work_events e ON e.id=h.source_event AND e.owner=h.entry_id
                WHERE e.id IS NULL""").fetchall()
            assert db.execute("select project from pass_budget_origin").fetchone()==(str(src),)
        for p in [src,dst]:
            with closing(sqlite3.connect(p/".ori/ledger.db")) as db, db:
                assert db.execute("pragma foreign_key_check").fetchall()==[]
    with ExitStack() as stack:
        cli=start(stack,binary,root/"home",os.environ)
        move_reply = Mcp(cli).call("task_move",src,**args)
        assert move_reply==reply
    back={"author":{"kind":"owner"},"task":target,"parent":source_root,"to_project":str(src),"request_key":"move-back"}
    # Only the committed source-removal transaction advances this journal marker.
    with closing(sqlite3.connect(dst/".ori/ledger.db")) as db, db:
        db.execute("CREATE TRIGGER interrupt_move BEFORE UPDATE OF phase ON subtree_move "
                   "WHEN NEW.phase='removed' BEGIN SELECT RAISE(ABORT,'interrupted source removal'); END")
    with ExitStack() as stack:
        cli=start(stack,binary,root/"home",os.environ)
        raw=Mcp(cli).send("tools/call",{"name":"task_move","arguments":{"project":str(dst),**back}})
        assert raw.get("isError") and raw["structuredContent"]["code"] == "internal",raw
        with closing(sqlite3.connect(src/".ori/ledger.db")) as db, db:
            assert db.execute("SELECT phase FROM subtree_move").fetchall()==[("installed",)]
            assert db.execute("SELECT count(*) FROM subtree_move_receipts r JOIN subtree_move m "
                              "ON r.job=m.job AND r.result=m.result").fetchone()==(1,)
        with closing(sqlite3.connect(root/"home/ledger.db")) as db, db:
            assert db.execute("SELECT committed,done FROM subtree_moves WHERE request_key='move-back'").fetchone()==(0,0)
    with closing(sqlite3.connect(dst/".ori/ledger.db")) as db, db:
        db.execute("DROP TRIGGER interrupt_move")
    with ExitStack() as stack:
        cli=start(stack,binary,root/"home",os.environ)
        m=Mcp(cli)
        returned=m.call("task_move",dst,**back)
        move_reply = m.call("task_move",dst,**back)
        assert returned==move_reply
        restored=ids_after_move(returned,dst,src)
        assert restored[target]!=source
        assert m.call("task_show",src,task=restored[mapping[kid]])["status"]=="blocked"
        assert not list((src/".ori/tasks").glob("*/tasks.md"))
        assert not list((dst/".ori/tasks").glob("*/tasks.md"))
        for recovery in ("keyless retry", "ordinary read", "ordinary write", "independent move"):
            fresh=add(m,dst,"task",recovery)
            independent=add(m,dst,"task","Independent move") if recovery == "independent move" else None
            move={"author":{"kind":"owner"},"task":fresh,"parent":source_root,"to_project":str(src)}
            with closing(sqlite3.connect(dst/".ori/ledger.db")) as db, db:
                db.execute("CREATE TRIGGER temporary_failure BEFORE UPDATE OF phase ON subtree_move "
                           "WHEN NEW.phase='removed' BEGIN SELECT RAISE(ABORT,'temporarily unavailable'); END")
            failure=m.send("tools/call",{"name":"task_move","arguments":{"project":str(dst),**move}})
            assert failure.get("isError") and failure["structuredContent"]["code"] == "internal",failure
            with closing(sqlite3.connect(src/".ori/ledger.db")) as db, db:
                receipt=json.loads(db.execute("SELECT result FROM subtree_move WHERE phase='installed'").fetchone()[0])
            with closing(sqlite3.connect(dst/".ori/ledger.db")) as db, db:
                db.execute("DROP TRIGGER temporary_failure")
            if recovery == "keyless retry":
                move_reply = m.call("task_move",dst,**move)
                assert move_reply == receipt
            elif recovery == "ordinary write":
                created = add(m,src,"task","Write after interruption")
                assert created
            elif recovery == "independent move":
                second=m.call("task_move",dst,author={"kind":"owner"}, task=independent,parent=source_root,to_project=str(src))
                assert independent in ids_after_move(second,dst,src)
            relocated=ids_after_move(receipt,dst,src)[fresh]
            if recovery in ("ordinary write", "independent move"):
                for project, public_id, count in ((dst, fresh, 0), (src, relocated, 1)):
                    with closing(sqlite3.connect(project / ".ori/ledger.db")) as db:
                        assert not db.execute("SELECT job FROM subtree_move").fetchall()
                        assert db.execute("SELECT count(*) FROM task_ids WHERE public_id=?", (public_id,)).fetchone() == (count,)
            assert m.call("task_show",src,task=relocated)["title"] == recovery
            assert m.call("task_show",dst,task=fresh,error="not_found")
            if recovery != "keyless retry":
                move_reply = m.call("task_move",dst,**move)
                assert move_reply == receipt
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        api = Mcp(cli)
        budget_moves(api, src, dst)
        move_evidence(api, src, dst)
        upload_replacement(api, src, dst)
    print("Cross-project move remapped IDs and preserved provenance, completed passes and evidence through interrupted source removal.")
