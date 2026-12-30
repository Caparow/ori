"""Measure production Rust and JavaScript source with real Ori processes."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from urllib.parse import urlparse

import support


ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / "tests"
THRESHOLD = 90
PUBLIC_CHECKS = {"search-corpus", "subtree-move", "entry-status", "admin-api", "admin-browser", "backup-restore", "decisions",
                 "project-import", "registration", "large-artifact", "mcp-schema", "registration-snapshot", "registration-workers"}


def run(args, *, env=None, stdout=None):
    print("+", " ".join(map(str, args)), flush=True)
    return subprocess.run(args, cwd=ROOT, env=env, stdout=stdout, text=True, check=True)


def build(test, env):
    result = run(["cargo", "rustc", "--locked", "--message-format=json-render-diagnostics",
                  *(["--tests"] if test else ["--bin", "ori"]), "--", "-C", "instrument-coverage"],
                 env=env, stdout=subprocess.PIPE)
    binaries = [row["executable"] for line in result.stdout.splitlines()
                if (row := json.loads(line)).get("reason") == "compiler-artifact"
                and row["target"]["name"] == "ori" and row["profile"]["test"] == test and row["executable"]]
    if len(binaries) != 1:
        raise RuntimeError(f"expected one instrumented Ori {'test' if test else 'production'} binary: {binaries}")
    return binaries[0]


def lcov(path):
    files = {}
    for line in path.read_text().splitlines():
        if line.startswith("SF:"):
            source = (ROOT / line[3:]).resolve()
            lines = files.setdefault(source, {})
        elif line.startswith("DA:"):
            number, count, *_ = line[3:].split(",")
            lines[int(number)] = max(lines.get(int(number), 0), int(count))
    return files


def rust_lines(output, binary, tests):
    reports = []
    for name, exe in [("public", binary), ("unit", tests)]:
        raw = output / name
        if not list(raw.glob("*.profraw")):
            raise RuntimeError(f"missing {name} Rust profiles")
        profile = output / (name + ".profdata")
        run(["llvm-profdata", "merge", "-sparse", raw, "-o", profile])
        path = output / (name + ".lcov")
        with path.open("w") as report:
            run(["llvm-cov", "export", exe, "-format=lcov", "-instr-profile=" + str(profile),
                 str(ROOT / "src")], stdout=report)
        reports.append(lcov(path))

    # The test crate has distinct symbol hashes. Only production DA coordinates enter the denominator.
    public, unit = reports
    for path, counts in public.items():
        for line in counts:
            counts[line] = max(counts[line], unit.get(path, {}).get(line, 0))
    for path in (ROOT / "src").rglob("*.rs"):
        if path.name == "tests.rs" or path.name.endswith("_tests.rs"):
            continue
        if "tests" in path.relative_to(ROOT / "src").parts[:-1] and unit.get(path):
            continue
        if not public.get(path) and re.search(r"\bfn\s+\w+\s*\(", path.read_text()):
            raise RuntimeError(f"production Rust file missing from coverage map: {path}")
    return public


def js_lines(output):
    sources = {p for p in (ROOT / "src").rglob("*") if p.suffix in {".js", ".mjs"}}
    hashes = {sha256(p.read_bytes()).hexdigest(): p for p in sources}
    normalized = output / "v8"
    normalized.mkdir()
    observed = set()
    for index, path in enumerate((output / "browser").glob("*.json")):
        rows = []
        for row in json.loads(path.read_text())["result"]:
            origin = urlparse(row["url"])
            digest = row.get("sourceHash")
            if origin.scheme == "file" or digest not in hashes:
                continue
            actual = hashes[digest]
            observed.add(actual)
            rows.append(dict(row, url=actual.as_uri()))
        if rows:
            (normalized / f"coverage-{os.getpid()}-1234567890123-{index}.json").write_text(json.dumps({"result": rows}))
    if observed != sources:
        raise RuntimeError(f"missing matching runtime JavaScript source: {sorted(sources - observed)}")

    path = output / "javascript.lcov"
    with path.open("w") as report:
        run(["node", "--test", "--experimental-test-coverage", "--test-reporter=lcov",
             *["--test-coverage-include=" + str(p.relative_to(ROOT)) for p in sorted(sources)],
             TESTS / "support/v8-coverage.test.cjs"], env=dict(os.environ, ORI_V8_INPUT=str(normalized)), stdout=report)
    data = lcov(path)
    if data.keys() != sources:
        raise RuntimeError(f"JavaScript report has unexpected files: {data.keys() ^ sources}")
    for source, lines in data.items():
        text = source.read_text().splitlines()
        data[source] = {n: count for n, count in lines.items()
                        if text[n - 1].strip() and not text[n - 1].lstrip().startswith("//")}
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", action="store_true", help="report without enforcing the TUI and 90%% completion gates")
    parser.add_argument("--output-dir", type=Path, default=ROOT / "target/coverage",
                        help="parent for a fresh run directory containing raw profiles and the report")
    args = parser.parse_args()
    parent = args.output_dir.resolve()
    parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=parent))
    print("Coverage evidence:", output, flush=True)
    for name in ["unit", "public", "browser"]:
        (output / name).mkdir()
    env = dict(os.environ)
    env.setdefault("CARGO_TARGET_DIR", str(ROOT / "target/coverage-build"))
    env["ORI_BROWSER_COVERAGE"] = str(output / "browser")
    if not env.get("ORI_MODEL_DIR"):
        raise RuntimeError("use nix develop to supply the pinned offline embedding model")
    versions = {cmd: run(args, stdout=subprocess.PIPE).stdout.strip() for cmd, args in [
        ("rustc", ["rustc", "-vV"]), ("llvm-cov", ["llvm-cov", "--version"]),
        ("llvm-profdata", ["llvm-profdata", "--version"]), ("node", ["node", "--version"])]}
    binary = build(False, env)
    tests = build(True, env)
    run([tests], env=dict(env, LLVM_PROFILE_FILE=str(output / "unit/%m.profraw")))
    suites = sorted(TESTS.glob("check-*"))
    missing = PUBLIC_CHECKS - {s.stem.removeprefix("check-") for s in suites}
    if missing:
        raise RuntimeError(f"missing required public suites: {sorted(missing)}")
    if not args.measure:
        missing = {"check-tui.py", "check-tui-colors.py", "check-tui-workflows.py"} - {s.name for s in suites}
        if missing:
            raise RuntimeError(f"missing real PTY suites: {sorted(missing)}")
    for suite in suites:
        runtime = {".py": sys.executable, ".mjs": "node", ".sh": "bash"}[suite.suffix]
        command = [runtime, suite, binary]
        run(command, env=dict(env, LLVM_PROFILE_FILE=str(output / "public/%m.profraw")))

    write_report(output, binary, tests, suites, versions, args.measure)


def write_report(output, binary, tests, suites, versions, measure):
    data = rust_lines(output, binary, tests) | js_lines(output)
    files = {str(p.relative_to(ROOT)): {"covered": sum(c > 0 for c in lines.values()),
             "lines": len(lines), "missed": [n for n, c in lines.items() if c == 0]}
             for p, lines in sorted(data.items())}
    covered = sum(row["covered"] for row in files.values())
    total = sum(row["lines"] for row in files.values())
    result = {"covered": covered, "lines": total, "files": files, "versions": versions,
              "suites": [p.name for p in suites], "binary": binary, "test_binary": tests,
              "binary_sha256": sha256(Path(binary).read_bytes()).hexdigest(),
              "test_binary_sha256": sha256(Path(tests).read_bytes()).hexdigest(),
              "source_sha256": {name: sha256((ROOT / name).read_bytes()).hexdigest() for name in files},
              "head": run(["git", "rev-parse", "HEAD"], stdout=subprocess.PIPE).stdout.strip()}
    (output / "coverage.json").write_text(json.dumps(result, indent=2) + "\n")
    for suffixes in ({".rs"}, {".js", ".mjs"}):
        rows = [row for name, row in files.items() if Path(name).suffix in suffixes]
        hits, count = sum(r["covered"] for r in rows), sum(r["lines"] for r in rows)
        print(f"{'/'.join(sorted(suffixes))}: {hits}/{count} ({100 * hits / count:.2f}%)")
    print(f"Total: {covered}/{total} ({100 * covered / total:.2f}%). Report: {output / 'coverage.json'}")
    if not measure and covered * 100 < THRESHOLD * total:
        raise SystemExit(f"coverage below {THRESHOLD}%")


if __name__ == "__main__":
    main()
