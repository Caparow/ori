"""Measure public log-append latency on two projects writing concurrently."""
from contextlib import ExitStack
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import statistics
import sys
import tempfile
import time
from threading import Barrier

from support.daemon import start_daemon as start
from support.harness import Mcp, invoke
binary = sys.argv[1]
samples = 200

def measure(values):
    values = sorted(values)
    return {"count": len(values), "p50_ms": round(statistics.median(values), 2),
            "p95_ms": round(values[(len(values)*95-1)//100], 2),
            "p99_ms": round(values[(len(values)*99-1)//100], 2)}

with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp).resolve()
    cli = start(stack, binary, root / "home", os.environ)
    projects = []
    for name in ("left", "right"):
        p = root / name
        p.mkdir()
        api = Mcp(cli)
        invoke(cli,p,"project","add")
        task = api.call("task_add", p, type="task", title="Log benchmark", desc="Measure log append time",
                        author={"kind":"agent","agent":"benchmark","session":"log-append"})
        projects.append((p,api,task["id"]))
    ready = Barrier(len(projects), timeout=15)
    def batch(item):
        p,api,task_id = item
        times = []
        ready.wait()
        first = time.monotonic_ns()
        for i in range(samples):
            begin = time.monotonic_ns()
            api.call("task_log",p,task=task_id,author={"kind":"owner"},text=f"{i:04} " + "trace content " * 35)
            times.append((time.monotonic_ns()-begin)/1e6)
        return first, time.monotonic_ns(), {"all":measure(times),"first_50":measure(times[:50]),"last_50":measure(times[-50:])}
    started = time.monotonic()
    with ThreadPoolExecutor(max_workers=2) as workers:
        intervals = list(workers.map(batch,projects))
    assert max(start for start, _, _ in intervals) < min(end for _, end, _ in intervals), intervals
    results = [report for _, _, report in intervals]
    print(json.dumps({"binary":binary,"wall_seconds":round(time.monotonic()-started,2),"projects":results},indent=2))
