import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { Daemon, ProjectService } from "ori-api";

const WAIT_MS = 10000;
const POLL_MS = 20;

export async function until(check, label) {
  const deadline = Date.now() + WAIT_MS;
  while (!(await check())) {
    assert(Date.now() < deadline, label);
    await pause(POLL_MS);
  }
}

const LISTENING = /Ori listening on (http:\/\/127\.0\.0\.1:\d+)\//;

export async function fixture(t) {
  const dir = await realpath(await mkdtemp(join(tmpdir(), "ori-pi-")));
  const project = join(dir, "project");
  await mkdir(project);
  const proc = spawn(process.env.ORI_BIN, ["--port", "0", "serve"], {
    env: { ORI_HOME: join(dir, "home"), HOME: dir },
  });
  const exit = once(proc, "exit");
  t.after(async () => {
    proc.kill("SIGINT");
    await exit;
    await rm(dir, { recursive: true, force: true });
  });
  let log = "";
  proc.stderr.setEncoding("utf8").on("data", chunk => {
    log += chunk;
  });
  await until(() => {
    if (proc.exitCode !== null) throw new Error(log);
    return LISTENING.test(log);
  }, "Ori listening");
  const origin = log.match(LISTENING)[1];
  const port = new URL(origin).port;
  const daemon = new Daemon(port, fetch);
  const client = daemon.client(new AbortController().signal);
  await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("ORI", project));
  return { dir, project, origin, port, daemon, client, proc };
}
