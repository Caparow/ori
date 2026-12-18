"""Compare equivalent task operations through the released and candidate MCP servers."""
import argparse
from contextlib import ExitStack
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import runpy
from statistics import median
import sqlite3
import tempfile
from support.static_snapshot import entry, write
from time import perf_counter_ns


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
DEPTH = 12
SAMPLES = 32


def run(binary, legacy):
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
        root = Path(tmp).resolve()
        project = root / "bench"
        project.mkdir()
        cli = support["start"](stack, str(binary), root / "home", os.environ)
        support["invoke"](cli, project, *(["register"] if legacy else ["project", "add"]))
        mcp = support["Mcp"](cli)

        def add(number, parent):
            title = f"Task {number}"
            args = {"parent": parent} if parent else {}
            actor = ({"author_agent":"bench", "author_session":"one"} if legacy else
                     {"author":{"kind":"agent","agent":"bench","session":"one"}})
            return mcp.call("task_add", project, type="sub_task" if parent else "task",
                            title=title, desc=title, **actor, **args)["id"]

        root_task = add(0, None)
        leaf = root_task
        for number in range(1, DEPTH + 1):
            leaf = add(number, leaf)
        leaf_args = {"id" if legacy else "task": leaf}
        group_args = {"parent": root_task}
        owner = {"kind": "owner"}
        def block(number):
            times = {}
            def measure(name, fn):
                start = perf_counter_ns()
                result = fn()
                times[name] = (perf_counter_ns() - start) / 1e6
                return result
            measure("add", lambda: add(number, root_task))
            task = measure("get_depth_12", lambda: mcp.call(
                "task_get" if legacy else "task_show", project, **leaf_args))
            assert task["title"] == f"Task {DEPTH}"
            children = measure("list_children", lambda: mcp.call(
                "task_list", project, limit=32, **group_args))
            assert children["items"]
            measure("append_note", lambda: mcp.call("task_note", project, author=owner,
                    text=f"Note {number}", **leaf_args))
            return times

        block(DEPTH + 1)
        samples = [block(DEPTH + 2 + i) for i in range(SAMPLES)]
        return {op: median(s[op] for s in samples) for op in samples[0]}


def trace(binary, legacy):
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
        project = Path(tmp).resolve() / "trace"
        project.mkdir()
        cli = support["start"](stack, str(binary), project.parent / "home", os.environ)
        support["invoke"](cli, project, *(["register"] if legacy else ["project", "add"]))
        mcp = support["Mcp"](cli)
        parent = None
        timings = {}
        for depth in range(1, 32):
            kind = "sub_task" if parent else "task"
            actor = ({"author_agent":"tracer", "author_session":"depth"} if legacy else
                     {"author":{"kind":"agent","agent":"tracer","session":"depth"}})
            row = mcp.call("task_add", project, type=kind, title="Trace", desc="Measure depth",
                           **actor, **({"parent": parent} if parent else {}))
            owner = row["id"]
            args = {"id" if legacy else "task": owner}
            parent = owner
            if depth in (1, 16, 31):
                write, read = [], []
                for sample in range(11):
                    start = perf_counter_ns()
                    mcp.call("task_update", project,
                             title=f"Depth {depth} sample {sample}", **args, **({} if legacy else actor))
                    written = perf_counter_ns()
                    events = mcp.call("task_history",
                                      project, **args)["events"]
                    end = perf_counter_ns()
                    assert events
                    if sample:
                        write.append((written - start) / 1e6)
                        read.append((end - written) / 1e6)
                timings[depth] = {"write_ms": median(write), "history_ms": median(read)}
        with sqlite3.connect(project / ("agents/ledger/ledger.db" if legacy else ".ori/ledger.db")) as db:
            origins = db.execute("SELECT sum(length(CAST(origin AS BLOB))) FROM work_nodes").fetchone()[0]
            count, addresses = db.execute(
                "SELECT count(*),sum(length(CAST(address AS BLOB))) FROM work_events").fetchone()
        return {"origin_bytes": origins, "event_owner_bytes": addresses,
                "events": count, "by_depth": timings}


def registration(binary):
    results = {}
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        project = root / "bench"
        project.mkdir()
        rows = []
        for index in range(1, 51):
            label = f"WORK-{index:02}"
            rows.append(entry(label, f"Task {index}"))
            rows.append(entry(f"{label}-M01", "Review", type="milestone", parent=label))
        snapshot = write(root / "snapshot", rows)

        def measure(cli, name, *args):
            start = perf_counter_ns()
            support["invoke"](cli, project, "project", *args)
            results[name] = (perf_counter_ns() - start) / 1e6

        with ExitStack() as stack:
            cli = support["start"](stack, str(binary), root / "home", os.environ)
            measure(cli, "add", "add")
            measure(cli, "repeat", "add")
            measure(cli, "import", "import", snapshot)
            measure(cli, "retry", "import", snapshot)
        with ExitStack() as stack:
            cli = support["start"](stack, str(binary), root / "home", os.environ)
            measure(cli, "restart", "add")
            measure(cli, "retry_restart", "import", snapshot)
        with sqlite3.connect(project / ".ori/ledger.db") as db:
            assert db.execute("SELECT count(*) FROM work_nodes").fetchone() == (len(rows),)
            assert db.execute("PRAGMA foreign_key_check").fetchall() == []
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--control", action="store_true", help="Use the previous API on both sides")
    parser.add_argument("--depth-trace", action="store_true", help="Inspect audit storage at depths 1, 16 and 31")
    parser.add_argument("--registration", action="store_true",
                        help="Compare registration and static import on two snapshot-capable binaries")
    parser.add_argument("--rounds", type=int, default=6)
    args = parser.parse_args()
    binaries = {"reference": args.reference.resolve(), "candidate": args.candidate.resolve()}
    print(json.dumps({"sha256": {name: sha256(path.read_bytes()).hexdigest()
          for name, path in binaries.items()}, "platform": platform.platform(), "logical_cpus": os.cpu_count(),
          "samples": SAMPLES, "depth": DEPTH}), flush=True)
    if args.depth_trace:
        for side, binary in binaries.items():
            print(json.dumps({side: trace(binary, side == "reference" or args.control)}), flush=True)
        return
    results = []
    for index in range(args.rounds):
        order = tuple(binaries) if index % 2 == 0 else tuple(reversed(binaries))
        initial_load = os.getloadavg()
        timings = {side: registration(binaries[side]) if args.registration else
                   run(binaries[side], side == "reference" or args.control) for side in order}
        ratio = {op: ms / timings["reference"][op] for op, ms in timings["candidate"].items()}
        results.append(ratio)
        print(json.dumps({"round": index + 1, "ms": timings, "ratio": ratio,
                          "load_start": initial_load, "load_end": os.getloadavg()}), flush=True)
    print(json.dumps({"median_candidate_over_reference": {
        op: median(row[op] for row in results) for op in results[0]}}))


if __name__ == "__main__":
    main()
