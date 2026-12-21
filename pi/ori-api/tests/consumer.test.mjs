import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFile, mkdir, symlink } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { Author, input, TaskService } from "ori-api";
import { fixture, until } from "../../tests/fixture.mjs";

async function consumer(cwd) {
  const env = { HOME: cwd, PATH: process.env.PATH };
  if (process.env.ORI_API_PACKAGE) {
    await mkdir(join(cwd, "node_modules"));
    await symlink(process.env.ORI_API_PACKAGE, join(cwd, "node_modules/ori-api"));
  } else {
    const tarball = execFileSync("npm", ["pack", "--silent", "--ignore-scripts", "--pack-destination", cwd], {
      cwd: new URL("../", import.meta.url), env, encoding: "utf8",
    }).trim();
    execFileSync("npm", ["install", "--offline", "--ignore-scripts", "--no-audit", "--no-fund", "./" + tarball], { cwd, env });
  }
  await copyFile(new URL("consumer.mts", import.meta.url), join(cwd, "consumer.mts"));
  execFileSync("tsc", ["--target", "ES2023", "--module", "ESNext", "--moduleResolution", "bundler",
    "--strict", "consumer.mts"], { cwd, env, stdio: "inherit" });
  return import(pathToFileURL(join(cwd, "consumer.mjs")).href);
}

test("an independent TypeScript plugin reads, subscribes and cancels without Pi", async t => {
  const { client, dir, project, port } = await fixture(t);
  const { read, Daemon, Changes, Refusal } = await consumer(dir);
  const daemon = new Daemon(port, fetch);
  const stop = new AbortController();
  const updates = [];
  const changes = new Changes(daemon, {
    online: connected => updates.push(connected),
    invalidate: () => updates.push("stale"),
    changed: () => updates.push("refresh"),
  });
  t.after(() => changes.setActive(false));
  changes.setActive(true);
  await until(() => changes.online, "SSE snapshot");
  const description = "harbour ".repeat(1200);
  const { task } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
    project, type: "task", author: new Author("owner", undefined, undefined), title: "Review", desc: description,
  }));
  await until(() => updates.includes("refresh"), "SSE change");
  assert.deepEqual(updates.slice(0, 3), [true, "stale", "refresh"]);
  changes.setActive(false);
  assert(!changes.online);
  assert.deepEqual(await read(daemon, project, task.id, stop.signal), { revision: task.revision, description });
  assert.equal(typeof task.revision, "bigint");
  await assert.rejects(read(daemon, project, "ORI-T-999", stop.signal),
    error => error instanceof Refusal && error.failure.code === "not_found");
  stop.abort();
  await assert.rejects(read(daemon, project, task.id, stop.signal), { name: "AbortError" });
});
