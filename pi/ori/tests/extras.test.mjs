import assert from "node:assert/strict";
import test from "node:test";
import { mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { input, ArtifactService, ProjectService, TaskService } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { registrationDefault } from "../dist/ui/register.js";
import { workspaceAttention } from "../dist/ui/browse.js";
import { add, back, down, end, enter, esc, f2, isSelected, owner, save, registerProject, startFlow, saveReviewed, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

const register = (fx, name) => registerProject(fx, join(fx.dir, name), name.toUpperCase());

test("tabs show attention badges", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  await add(client, project, "Stuck", { status: "blocked" });
  await startFlow(client, project, "Waiting job", "crew");
  const quiet = await register(fx, "quiet");
  const lost = await register(fx, "lost");
  await add(client, lost, "Hidden question", { type: "decision", options: ["a", "b"] });
  await rename(lost, lost + "-moved");
  const session = createWorkbenchSession();
  session.projects.push(quiet, lost);
  const view = ui(t, fx, { session });
  await view.ready("Which?");
  const header = () => view.screen().split("\n")[1];
  await view.ready("project (3)");
  assert(!/quiet \(/.test(header()), header());
  assert(header().includes("lost (!)"), header());
});

test("the tab count matches the badge in project scope", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  await add(client, project, "Stuck", { status: "blocked" });
  await startFlow(client, project, "Waiting job", "crew");
  const scoped = await workspaceAttention(client, project);
  assert.equal(scoped.count, 3n);
  const view = ui(t, fx, { workspaceAttention: () => workspaceAttention(client, project) });
  await view.ready("Which?");
  await view.ready("project (3)");
});


test("the register form offers a path by location", async t => {
  const fx = await fixture(t);
  const root = join(fx.dir, "rooted");
  await mkdir(join(root, ".ori"), { recursive: true });
  await writeFile(join(root, ".ori", "ledger.db"), "");
  const deep = join(root, "src", "deep");
  await mkdir(deep, { recursive: true });
  const bare = join(fx.dir, "bare");
  await mkdir(bare);
  assert.deepEqual(registrationDefault(deep, []), { path: root, note: "" });
  assert.deepEqual(registrationDefault(bare, []), { path: bare, note: "" });
  assert.deepEqual(registrationDefault(deep, [root]), { path: "", note: "Already registered as " + root });
  assert.deepEqual(registrationDefault(deep, [fx.dir]), { path: root, note: "" });
});

async function openRegisterForm(t, fx, directory) {
  const view = ui(t, fx, { currentProject: () => undefined, workingDirectory: () => directory });
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("↵ open");
  view.send(end);
  await view.ready("Register project…");
  view.send(enter);
  await view.ready("Path");
  return view;
}

const registered = async fx => (await fx.client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}))).projects;

test("a registered project appears after review", async t => {
  const fx = await fixture(t);
  const directory = join(fx.dir, "newproj");
  await mkdir(directory);
  const view = await openRegisterForm(t, fx, directory);
  assert(view.screen().includes("newproj"), view.screen());
  view.send(save);
  await view.ready("Review");
  assert(view.screen().includes("Register project"), view.screen());
  view.send(save);
  await until(async () => (await registered(fx)).some(path => path.endsWith("newproj")), "project registered");
  await view.ready("[newproj]");
});

test("Escape on the review registers nothing", async t => {
  const fx = await fixture(t);
  const directory = join(fx.dir, "never");
  await mkdir(directory);
  let closed = false;
  const view = await openRegisterForm(t, fx, directory);
  view.pane.dispose();
  const again = ui(t, fx, { currentProject: () => undefined, workingDirectory: () => directory, done() { closed = true; again.pane.dispose(); } });
  await again.ready("Nothing needs you right now");
  again.send("p");
  await again.ready("↵ open");
  again.send(end, enter);
  await again.ready("Path");
  again.send(save);
  await again.ready("Review");
  again.send(esc);
  assert(closed);
  assert(!(await registered(fx)).some(path => path.endsWith("never")));
});

async function storeBlob(fx, bytes, name) {
  await fx.client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
    project: fx.project, author: owner, name, filename: name, bytesBase64: bytes.toString("base64"),
  }));
}

async function openFile(t, fx, directory, name) {
  const view = ui(t, fx, { workingDirectory: () => directory });
  await view.ready("Nothing needs you right now");
  view.send("6");
  await view.ready(name);
  view.send(enter);
  await view.ready("Location");
  return view;
}

test("a saved copy has the same bytes", async t => {
  const fx = await fixture(t);
  const out = join(fx.dir, "out");
  await mkdir(out);
  const bytes = randomBytes(200_000);
  await storeBlob(fx, bytes, "blob.bin");
  const view = await openFile(t, fx, out, "blob.bin");
  assert(view.screen().includes("s save copy"), view.screen());
  view.send("s");
  await view.ready("Save to local path");
  view.send(save);
  await view.ready("Review");
  assert(view.screen().includes("blob.bin"), view.screen());
  assert(!view.screen().includes("Replaces"), view.screen());
  view.send(save);
  await until(async () => (await readFile(join(out, "blob.bin")).catch(() => Buffer.alloc(0))).length === bytes.length, "copy written");
  assert.deepEqual(await readFile(join(out, "blob.bin")), bytes);
});

test("a saved copy names an overwrite and linked files offer none", async t => {
  const fx = await fixture(t);
  const out = join(fx.dir, "out2");
  await mkdir(out);
  await writeFile(join(out, "blob.bin"), "old");
  await storeBlob(fx, Buffer.from("new bytes"), "blob.bin");
  const view = await openFile(t, fx, out, "blob.bin");
  view.send("s");
  await view.ready("Save to local path");
  view.send(save);
  await view.ready("Replaces the existing file");
  view.send(back);
  view.send(f2);
  assert.equal(await readFile(join(out, "blob.bin"), "utf8"), "old");
  const linked = join(fx.dir, "out3");
  await mkdir(linked);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "Spec", location: "https://example.org/spec" }));
  const other = ui(t, fx, { workingDirectory: () => linked });
  await other.ready("Nothing needs you right now");
  other.send("6");
  await other.ready("Spec");
  other.send(enter);
  await other.ready("Location");
  assert(!other.screen().includes("save copy"), other.screen());
  other.send("s");
  assert(!other.screen().includes("Save to local path"), other.screen());
});

async function selectRow(view, title, loaded = "e edit") {
  for (let i = 0; i < 12 && !isSelected(view.screen(), title); i++) view.send(down);
  await view.ready(loaded);
}

test("reopening an unsaved move draft says it was restored", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const alpha = await add(client, project, "Alpha", { status: "in-progress" });
  await add(client, project, "Bravo", { status: "in-progress" });
  await add(client, project, "Cargo", { parent: alpha.id });
  const view = ui(t, fx);
  await view.ready("Alpha");
  view.send("4");
  await view.ready("[4 Tasks]");
  await selectRow(view, "Cargo");
  view.send("m");
  await view.ready("Find a parent");
  assert(!view.screen().includes("Draft restored"), view.screen());
  view.send(..."brav", f2);
  await view.ready("e edit");
  view.send("m");
  await view.ready("Find a parent");
  assert(view.screen().includes("Draft restored"), view.screen());
  assert(view.screen().includes("brav"), view.screen());
});

test("reopening an unsaved registration draft says it was restored in place of the path note", async t => {
  const fx = await fixture(t);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send(":", ..."Register project", enter);
  await view.ready("Already registered as " + fx.project);
  assert(!view.screen().includes("Draft restored"), view.screen());
  view.send(..."/x", f2);
  await view.ready("Nothing needs you right now");
  view.send(":", ..."Register project", enter);
  await view.ready("Draft restored");
  assert(!view.screen().includes("Already registered as"), view.screen());
});

test("a task moves under another task", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const alpha = await add(client, project, "Alpha", { status: "in-progress" });
  const bravo = await add(client, project, "Bravo", { status: "in-progress" });
  const cargo = await add(client, project, "Cargo", { parent: alpha.id });
  const view = ui(t, fx);
  await view.ready("Alpha");
  view.send("4");
  await view.ready("[4 Tasks]");
  await selectRow(view, "Cargo");
  view.send("m");
  await view.ready("Find a parent");
  view.send(..."brav", "\t");
  await view.ready("New parent");
  assert(view.screen().includes(bravo.id), view.screen());
  assert(!view.screen().includes(cargo.id + "  Cargo"), view.screen());
  await saveReviewed(view);
  await until(async () => (await readTask(client, project, cargo.id)).task.parent === bravo.id, "moved");
});

test("move is not offered on archived branches", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Harbour", { status: "in-progress" });
  await add(client, project, "Pier", { parent: root.id });
  await add(client, project, "Dock", { status: "in-progress" });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project, task: root.id, author: owner, archiveDisposition: "cancelled" }));
  const view = ui(t, fx);
  await view.ready("Dock");
  view.send("4");
  await view.ready("[4 Tasks]");
  view.send("v", "v");
  await view.ready("Harbour");
  await selectRow(view, "Pier", "Read only");
  view.send("m");
  assert(!view.screen().includes("Find a parent"), view.screen());
  view.send("a");
  assert(!view.screen().includes("Move task"), view.screen());
});

test("the palette opens the Timeline", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Lighthouse repair", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Lighthouse repair");
  view.send(":");
  await view.ready("Register project");
  for (const entry of ["Needs you", "Decisions", "Timeline", "Tasks", "Flows", "Files", "Search", "New task", "Project  "]) {
    assert(view.screen().includes(entry), entry + "\n" + view.screen());
  }
  await view.ready("ORI-T-1  Lighthouse repair");
  view.send(..."time");
  await view.ready(":time  ·  1/1");
  view.send(enter);
  await view.ready("[3 Timeline]");
});

test("the palette filters tasks and Escape closes it", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Lighthouse repair", { status: "in-progress" });
  await add(fx.client, fx.project, "Pier survey", { status: "in-progress" });
  let closed = false;
  const view = ui(t, fx, { done() { closed = true; view.pane.dispose(); } });
  await view.ready("Pier survey");
  view.send(":");
  await view.ready("ORI-T-2  Pier survey");
  view.send(..."light");
  await view.ready(":light  ·  1/1");
  assert(!view.screen().includes("ORI-T-2  Pier survey"), view.screen());
  view.send(enter);
  await view.ready("Lighthouse repair");
  assert(view.screen().includes("⌫ back") || view.screen().includes("←/⌫ back"), view.screen());
  view.send(":");
  await view.ready("Register project");
  view.send(esc);
  assert(closed);
});
