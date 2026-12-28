"""Generic cross-skill public scenario for a disposable project and service."""
import argparse
import base64
from contextlib import ExitStack
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

from support.daemon import start_daemon as start
from support.harness import ids_after_move, Mcp, invoke
from support.search import until

def review_passes(base, project):
    coordinator = Mcp(base)
    def call(tool, **args):
        return coordinator.call(tool, project, **args)
    task = call("task_add", type="task", author={"kind":"agent","agent":"coordinator","session":"review"}, title="Adopt reviewed change", desc="Record independent architecture, functional and style checks")["id"]
    pr = call("task_add", parent=task, type="pull_request", author={"kind":"agent","agent":"coordinator","session":"review"}, title="Verify transport", desc="Retain verification with the original owner")["id"]
    for deadline in ["2100-02-29T00:00:00Z","2000-13-01T00:00:00Z","2099-04-31T00:00:00Z","2099-01-01T24:00:00Z",
                     "2099-01-01T00:00:60Z","2099/01/01T00:00:00Z","2099-AA-01T00:00:00Z"]:
        call("flow_budget_adopt", author={"kind":"owner"}, task=task, used=1, cap=4, deadline=deadline, error="invalid_argument")
    adoption = dict(task=task, used=1, cap=4, deadline="2400-02-29T23:59:59Z")
    initial=call("flow_budget_adopt", author={"kind":"owner"}, **adoption)
    assert initial["adopted"]==initial["used"]==1 and initial["deadline"]==adoption["deadline"]
    call("flow_budget_adopt", author={"kind":"owner"}, **dict(adoption,cap=5), error="conflict")
    call("flow_start", author={"kind":"owner"}, task=pr)
    lenses=[
        ("architecture","Trace owner boundaries","Ownership preserved"),
        ("functional","Recover the interrupted request","Recovery verified"),
        ("style","Check the public naming contract","Names match the schema"),
    ]
    for index,(lens,assignment,outcome) in enumerate(lenses):
        reviewer=Mcp(base)
        request=dict(task=pr,key=lens,assignment=assignment)
        reservation=reviewer.call("flow_pass_reserve",project,author={"kind":"owner"}, **request,request_key="reserve-"+lens)
        assert reservation["used"]==index+2 and reservation["cap"]==4
        reserve_reply = call("flow_pass_reserve",author={"kind":"owner"}, **request,request_key="reserve-"+lens)
        assert reserve_reply==reservation
        call("flow_pass_assert_idle",task=task,error="open_passes")
        state=call("flow_status",task=pr)
        assert len(state["open_passes"])==1 and state["open_passes"][0]["assignment"]==assignment
        call("flow_close",author={"kind":"owner"}, task=pr,outcome="premature",error="open_passes")
        reviewer.call("flow_pass_finish",project,author={"kind":"owner"}, task=pr,key=lens,outcome=outcome)
        call("flow_pass_finish",author={"kind":"owner"}, task=pr,key=lens,outcome="Contradictory outcome",error="conflict")
        assert_idle_reply = call("flow_pass_assert_idle",task=task)
        assert assert_idle_reply["idle"]
    call("flow_pass_reserve",author={"kind":"owner"}, task=pr,key="fourth",assignment="Exceed cap",error="budget_exhausted")
    call("flow_await",author={"kind":"owner"}, task=pr,reason="Waiting for the explicit release decision",wait_key="approval",checkpoint="Three reviews recorded",next="Read the decision")
    call("flow_resume",author={"kind":"owner"}, task=pr,wait_key="different",answer="Unrelated reply",error="conflict")
    waiting=Mcp(base).call("flow_status",project,task=pr)
    assert waiting["state"]=="waiting" and waiting["checkpoint"]=="Three reviews recorded"
    assert waiting["wait"]["key"]=="approval"
    call("flow_resume",author={"kind":"owner"}, task=pr,wait_key="approval",answer="Owner accepted")
    call("flow_close",author={"kind":"owner"}, task=pr,outcome="All three contracted reviews recorded")
    destination=project.parent/"review-archive"
    destination.mkdir()
    invoke(base,destination,"project", "add")
    result=coordinator.call("task_move",project,author={"kind":"owner"}, task=task,to_project=str(destination),request_key="move-reviewed")
    move_reply = coordinator.call("task_move",project,author={"kind":"owner"}, task=task,to_project=str(destination),request_key="move-reviewed")
    assert move_reply==result
    call("task_show",task=pr,error="not_found")
    mapping = ids_after_move(result, project, destination)
    assert set(mapping) == {task, pr}
    task, pr = mapping[task], mapping[pr]
    recipient=Mcp(base)
    assert_idle_reply = recipient.call("flow_pass_assert_idle",destination,task=task)
    assert assert_idle_reply["idle"]
    history=recipient.call("task_history",destination,task=pr)["events"]
    for key,assignment,outcome in lenses:
        assert any(e.get("key")==key and e.get("assignment")==assignment for e in history)
        assert any(e.get("key")==key and e.get("outcome")==outcome for e in history)
    moved=recipient.call("flow_status",destination,task=pr)
    assert moved["state"]=="closed" and moved["outcome"]=="All three contracted reviews recorded"
    events=recipient.call("task_history",destination,task=pr)["events"]
    assert [e["type"] for e in events if e["type"] in {"flow_start","flow_await","flow_resume","flow_close"}]==["flow_close","flow_resume","flow_await","flow_start"]
    expired=call("task_add",type="task",author={"kind":"agent","agent":"reviewer","session":"expired"},title="Expired review",desc="Expired owner budget")["id"]
    call("flow_budget_adopt",author={"kind":"owner"}, task=expired,used=0,deadline="2000-02-29T00:00:00Z")
    call("flow_start",author={"kind":"owner"}, task=expired)
    call("flow_pass_reserve",author={"kind":"owner"}, task=expired,key="expired",assignment="After deadline",error="deadline_reached")
    assert_idle_reply = call("flow_pass_assert_idle",task=expired)
    assert assert_idle_reply["idle"]


def exercise(binary):
    with tempfile.TemporaryDirectory() as temp, ExitStack() as stack:
        project = Path(temp).resolve() / "project"
        project.mkdir()
        base = start(stack, binary, project.parent / "home", os.environ)
        def cli(*args, stdin=None):
            out = subprocess.run([*base, *args], cwd=project, input=stdin, text=True, capture_output=True, timeout=12)
            assert out.returncode == 0, (args, out.stdout, out.stderr)
            return out.stdout
        cli("project", "add")
        m = Mcp(base)
        def call(tool, **args):
            return m.call(tool, project, **args)
        task=call("task_add", type="task", title="Release policy", author={"kind":"agent","agent":"owner-proxy","session":"verify"}, desc="Choose a release policy", acceptance="Inspect both branches", next="Collect measurements")["id"]
        review=call("task_add", parent=task, type="sub_task", title="Review", author={"kind":"agent","agent":"reviewer","session":"verify"}, desc="Review evidence", assignee="Reviewer")["id"]
        call("flow_budget_adopt", author={"kind":"owner"}, task=task, used=0, cap=2)
        call("flow_start", author={"kind":"owner"}, task=review)
        call("flow_pass_reserve",author={"kind":"owner"}, task=review,key="observe",assignment="Collect measurements",request_key="initial-reservation")
        for name, message in (("research-01","Hypothesis and evidence"),("plan-01","Accepted plan revision 2")):
            filename=f"{name}.md"
            body=f"# {name}\n\n{message}\n"
            cli("artifact","add","-","--task",task,"--name",name,"--filename",filename,stdin=body)
            stored=call("artifact_read",task=task,name=name,offset=0,length=1024)
            assert base64.b64decode(stored["bytes_base64"])==body.encode()
            until(lambda: call("search_query",text=message,mode="exact"), lambda page: bool(page["items"]))
        proof=b"verified comparison\n"
        a=call("artifact_add",author={"kind":"owner"}, task=review,name="measurements",filename="delta.txt",bytes_base64=base64.b64encode(proof).decode())
        e=call("task_log",task=task,text="Independent functional reviewer accepted comparison",working_revision="r2",evidence="Observed on both candidate branches",artifact_owner=review,artifact="measurements",artifact_revision=a["revision"], author={"kind":"owner"})
        assert e["event"]["artifact"]["sha256"]==hashlib.sha256(proof).hexdigest()
        finding=call("task_add",parent=review,type="defect",title="Incomplete handoff",author={"kind":"agent","agent":"reviewer","session":"verify"},desc="Observed incomplete handoff",blocking=True,severity="high",affected=review,evidence="An earlier client omitted revision attribution")["id"]
        call("task_update",author={"kind":"owner"}, task=finding,status="closed",disposition="completed",evidence="Independent reviewer verified both client paths")
        call("flow_pass_finish",author={"kind":"owner"}, task=review,key="observe",outcome="Compared both branches")
        call("flow_await",author={"kind":"owner"}, task=review,reason="Which policy should apply?",wait_key="policy",checkpoint="Evidence collected",next="Owner answer")
        question=call("task_add",type="decision", parent=review, author={"kind":"agent","agent":"fixture","session":"setup"},title="Which policy should apply?",options=["Recommended","Alternative"])
        call("task_log",task=task,text="Owner chose Alternative for compatibility",working_revision="r2",evidence="Owner reply, round 2", author={"kind":"owner"})
        answered=call("task_answer",task=question["id"],if_revision=question["revision"],answer=2,author={"kind":"owner"},reason="Compatibility evidence from review r2",request_key="owner-reply")
        assert answered["status"]=="closed" and answered["resolution"]=="answered" and answered["answer"]=="Alternative"
        handoff=Mcp(base)
        assert handoff.call("task_decisions",project,task=review,state="open")["items"]==[]
        rows=handoff.call("task_decisions",project,task=review,state="answered")["items"]
        assert [row["id"] for row in rows] == [question["id"]]
        details = handoff.call("task_show",project,task=question["id"])
        assert details["answerer"]=={"kind":"owner"} and details["reason"]=="Compatibility evidence from review r2"
        assert details["options"][0]=="Recommended"
        call("flow_resume", author={"kind":"owner"}, task=review,wait_key="policy",answer="Owner chose Alternative")
        call("flow_close",author={"kind":"owner"}, task=review,outcome="Independent verification recorded")
        call("task_update",author={"kind":"owner"}, task=review,status="closed",disposition="completed",
             evidence="Reviewed r2",error="invalid_argument")
        call("task_update",author={"kind":"owner"}, task=review,status="closed",disposition="completed",reason="Reviewed r2")
        assert call("task_history", task=review, status=["closed"])["events"][0]["description"] == "Reviewed r2"
        call("flow_pass_assert_idle",task=task)
        call("task_archive",task=task,author={"kind":"owner"},archive_disposition="completed",reason="Completed review and original measurements")
        other=Mcp(base)
        assert other.call("task_show",project,task=task)["archived"]
        assert other.call("task_history",project,task=review)["events"]
        assert other.call("task_show",project,task=question["id"])["answer"]=="Alternative"
        review_passes(base,project)
        print("Workflow, independent handoff and budgeted architecture, functional and style reviews passed")

if __name__=="__main__":
    ap=argparse.ArgumentParser()
    ap.add_argument("ori")
    exercise(ap.parse_args().ori)
