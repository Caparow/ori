import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { Daemon, ProjectService } from "ori-api";

const WAIT_MS = 10000;
const POLL_MS = 20;
const STOP_MS = 1000;
const LOG_LIMIT = 8192;

export async function until(check, label) {
  const deadline = performance.now() + WAIT_MS;
  while (!(await check())) {
    assert(performance.now() < deadline, label);
    await pause(POLL_MS);
  }
}

const LISTENING = /Ori listening on (http:\/\/127\.0\.0\.1:\d+)\//;

export function fixture(t) {
  return fixtureWithBinary(t, process.env.ORI_BIN);
}

export async function fixtureWithBinary(t, binary, existingProject) {
  const root = await mkdtemp(join(tmpdir(), "ori-pi-"));
  let stop;
  t.after(async () => {
    try {
      if (stop) await stop();
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
  const dir = await realpath(root);
  const project = existingProject ?? join(dir, "project");
  if (!existingProject) await mkdir(project);
  const proc = spawn(binary, ["--port", "0", "serve"], {
    env: { ORI_HOME: join(dir, "home"), HOME: dir },
    stdio: ["ignore", "ignore", "pipe"],
  });
  let failure;
  proc.once("error", error => { failure = error; });
  const exit = new Promise(resolve => proc.once("close", resolve));
  stop = async () => {
    if (proc.exitCode === null && proc.signalCode === null) proc.kill("SIGINT");
    const kill = setTimeout(() => proc.kill("SIGKILL"), STOP_MS);
    const timeout = new AbortController();
    try {
      await Promise.race([exit, pause(2 * STOP_MS, undefined, { signal: timeout.signal }).then(() => {
        throw new Error("Ori did not stop on SIGKILL");
      })]);
    } finally {
      clearTimeout(kill);
      timeout.abort();
    }
    assert.notEqual(proc.signalCode, "SIGKILL", "Ori did not stop on SIGINT");
  };
  let log = "";
  let origin;
  proc.stderr.setEncoding("utf8").on("data", chunk => {
    log += chunk;
    origin ??= log.match(LISTENING)?.[1];
    log = log.slice(-LOG_LIMIT);
  });
  await until(() => {
    if (failure) throw failure;
    if (proc.exitCode !== null || proc.signalCode !== null) throw new Error(log);
    return origin;
  }, "Ori listening");
  const port = new URL(origin).port;
  const daemon = new Daemon(port, fetch);
  const client = daemon.client(new AbortController().signal);
  await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("ORI", project));
  return { dir, project, origin, port, daemon, client, proc };
}
