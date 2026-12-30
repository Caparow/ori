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
import { savePath, registerForm, addFile, openFlow, openFiles, openAlpha, attentionProject, add, back, down, enter, esc, f2, isSelected, counted, owner, save, registerProject, right, startFlow, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

const register = (fx, name) => registerProject(fx, join(fx.dir, name), name.toUpperCase());

test("tabs show attention badges", async t => {
  const fx = await attentionProject(t);
  const { client, project } = fx;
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

test("the project tab includes blocked tasks and waiting flows in attention", async t => {
  const fx = await attentionProject(t);
  const { client, project } = fx;
  await startFlow(client, project, "Waiting job", "crew");
  const scoped = await workspaceAttention(client, project);
  assert.equal(scoped.status.counts.attention, 3n);
  const view = ui(t, fx, { workspaceAttention: () => workspaceAttention(client, project) });
  await view.ready("Which?");
  await view.ready("project (3)");
});


test("All Projects puts the workspace totals on the view tabs", async t => {
  const fx = await attentionProject(t);
  const { client, project } = fx;
  const other = await register(fx, "other");
  for (const title of ["First", "Second"]) await add(client, other, title, { type: "decision", options: ["a", "b"] });
  const sent = counted(fx, "/projectStatus");
  const view = ui(t, fx, { client: sent.client });
  await view.ready("[1 Needs you (2)]  2 Decisions (1)");
  const before = sent.bodies.length;
  view.send("\t");
  await view.ready("[All Projects]");
  await view.ready("[1 Needs you (4)]  2 Decisions (3)");
  assert.equal(sent.bodies.slice(before).filter(body => body.all).length, 1);
  view.send("4");
  await view.ready("1 Needs you (4)  2 Decisions (3)");
});

test("one all-projects read serves the list and the tabs of a refresh", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which?", { type: "decision", options: ["a", "b"] });
  const other = await register(fx, "other");
  const session = createWorkbenchSession();
  session.projects.push(other);
  const sent = counted(fx, "/projectStatus");
  const view = ui(t, fx, { session, client: sent.client });
  await view.ready("Which?");
  const reads = async keys => {
    const before = sent.bodies.length;
    view.send(...keys);
    await view.ready("[All Projects]");
    return sent.bodies.slice(before).filter(body => body.all).length;
  };
  view.send("\t");
  await view.ready("[other]");
  assert.equal(await reads(["\t"]), 1);
  assert.equal(await reads(["r"]), 1);
  assert.equal(await reads(["p"]), 1);
  view.send("\t");
  await view.ready("[project");
  const before = sent.bodies.length;
  view.send("p");
  await view.ready("Register project…");
  assert.equal(sent.bodies.slice(before).filter(body => body.all).length, 1);
});

test("a project that becomes unreadable under a listed view drops its counts", async t => {
  const fx = await fixture(t);
  const second = await register(fx, "second");
  for (const title of ["First", "Second", "Third"]) await add(fx.client, second, title, { type: "decision", options: ["a", "b"] });
  const session = createWorkbenchSession();
  session.projects.push(second);
  const view = ui(t, fx, { session });
  await view.ready("Nothing needs you right now");
  view.send("\t");
  await view.ready("[second (3)]");
  view.send("2");
  await view.ready("[2 Decisions (3)]");
  await rename(second, second + "-moved");
  view.send("r");
  await view.ready("[second (!)]");
  assert(view.screen().includes("1 Needs you  [2 Decisions]  3 Timeline"), view.screen());
});

test("a pinned task page refreshes the tab counts", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  await startFlow(client, project, "Waiting job", "crew");
  const view = ui(t, fx);
  await view.ready("Waiting job");
  await openFlow(view);
  view.send(enter);
  await view.ready("[4 Tasks]");
  await view.ready("[project (1)]");
  await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  view.pane.refresh();
  await view.ready("[project (2)]");
  assert(view.screen().includes("1 Needs you (2)  2 Decisions (1)"), view.screen());
});

test("the register form offers a path by location", async t => {
  const fx = await fixture(t);
  const root = await registerProject(fx, join(fx.project, "rooted"), "ROOTED");
  const deep = join(root, "src", "deep");
  await mkdir(deep, { recursive: true });
  const bare = join(fx.dir, "bare");
  await mkdir(bare);
  assert.deepEqual(await registrationDefault(fx.client, bare), { path: bare, note: "" });
  assert.deepEqual(await registrationDefault(fx.client, deep), { path: "", note: "Already registered as " + root });
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(root));
  assert.deepEqual(await registrationDefault(fx.client, deep), { path: root, note: "" });
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  assert.deepEqual(await registrationDefault(fx.client, deep), { path: root, note: "" });
});

async function openRegisterForm(t, fx, directory, overrides) {
  const view = ui(t, fx, { currentProject: () => undefined, workingDirectory: () => directory, ...overrides });
  await registerForm(view);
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
  view.pane.setOnline(false);
  view.pane.setProjectResolved(false);
  view.send(save);
  assert.match(view.screen(), /Offline · cannot save/);
  assert(!(await registered(fx)).includes(directory));
  view.pane.setOnline(true);
  view.pane.setProjectResolved(true);
  await view.ready("Review");
  assert.doesNotMatch(view.screen(), /Offline · cannot save/);
  view.send(save);
  await until(async () => (await registered(fx)).some(path => path.endsWith("newproj")), "project registered");
  await view.ready("[newproj]");
});

test("Escape on the review registers nothing", async t => {
  const fx = await fixture(t);
  const directory = join(fx.dir, "never");
  await mkdir(directory);
  let closed = false;
  const again = await openRegisterForm(t, fx, directory, { done() { closed = true; again.pane.dispose(); } });
  again.send(save);
  await again.ready("Review");
  again.send(esc);
  assert(closed);
  assert(!(await registered(fx)).some(path => path.endsWith("never")));
});

async function openFile(t, fx, directory, name) {
  const view = ui(t, fx, { workingDirectory: () => directory });
  await view.ready("Nothing needs you right now");
  await openFiles(view, name);
  view.send(enter);
  await view.ready("Location");
  return view;
}

test("a saved copy has the same bytes", async t => {
  const fx = await fixture(t);
  const out = join(fx.dir, "out");
  await mkdir(out);
  const bytes = randomBytes(200_000);
  await addFile(fx.client, fx.project, "blob.bin", undefined, bytes);
  const view = await openFile(t, fx, out, "blob.bin");
  assert(view.screen().includes("s save copy"), view.screen());
  await savePath(view);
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
  await addFile(fx.client, fx.project, "blob.bin", undefined, Buffer.from("new bytes"));
  const view = await openFile(t, fx, out, "blob.bin");
  await savePath(view);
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
  assert(isSelected(view.screen(), title), view.screen());
  await view.ready(loaded);
}

test("reopening an unsaved move draft says it was restored", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const alpha = await add(client, project, "Alpha", { status: "in-progress" });
  await add(client, project, "Bravo", { status: "in-progress" });
  await add(client, project, "Cargo", { parent: alpha.id });
  const view = ui(t, fx);
  await openAlpha(view);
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
  await openAlpha(view);
  await selectRow(view, "Cargo");
  view.send("m");
  await view.ready("Find a parent");
  await view.ready(bravo.id + "  Bravo");
  assert(!view.screen().includes(cargo.id + "  Cargo"), view.screen());
  view.send(..."brav");
  await view.ready("Bravo");
  assert(view.screen().includes(bravo.id), view.screen());
  assert(!view.screen().includes(cargo.id + "  Cargo"), view.screen());
  view.send(enter);
  await view.ready("New parent");
  view.send(save);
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
  view.send(right);
  // An archived branch starts folded and its children are read when it unfolds.
  await view.ready("◌ Pier");
  await selectRow(view, "Pier", "read only");
  assert(isSelected(view.screen(), "Pier"), view.screen());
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
  assert(view.screen().includes("Bksp back"), view.screen());
  view.send(":");
  await view.ready("Register project");
  view.send(esc);
  assert(closed);
});
