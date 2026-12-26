import assert from "node:assert/strict";
import test from "node:test";
import { chmod, lstat, mkdir, readdir, readFile, rename, stat, symlink, writeFile } from "node:fs/promises";
import { createHash, randomBytes } from "node:crypto";
import { join } from "node:path";
import { Artifact, Author, Event, EventData_Archive, EventData_Pass, input, ArtifactService, FlowService, ProjectService } from "ori-api";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { publishCopy } from "../dist/ui/edit.js";
import { browse, eventSentence, inspect, initialRoute } from "../dist/ui/browse.js";
import { EVENT_VERBS } from "../dist/ui/vocabulary.js";
import { add, back, beaconProject, end, enter, left, listing, owner, right, save, projectTab, registerProject, startFlow, saveReviewed, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

async function brokenProject(fx) {
  const lost = join(fx.dir, "lost");
  await mkdir(lost);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("LOST", lost));
  await add(fx.client, lost, "Hidden question", { type: "decision", options: ["a", "b"] });
  await rename(lost, lost + "-moved");
  return lost;
}

test("an unreadable project's tab never reads calm or empty", async t => {
  const fx = await fixture(t);
  const lost = await brokenProject(fx);
  const view = await projectTab(t, fx, lost);
  await view.ready("lost (!)");
  for (const key of ["1", "2", "4", "5"]) {
    view.send(key);
    await view.ready("lost could not be read");
    const screen = view.screen();
    assert(!screen.includes("Nothing needs you right now"), key + "\n" + screen);
    assert(!screen.includes("No items in this view"), key + "\n" + screen);
    assert(screen.includes("lost could not be read"), key + "\n" + screen);
    assert(screen.includes("r retry"), key + "\n" + screen);
  }
});

test("the palette offers no write on an unreadable project's tab", async t => {
  const fx = await fixture(t);
  const lost = await brokenProject(fx);
  const view = await projectTab(t, fx, lost);
  await view.ready("lost could not be read");
  view.send(":", ..."New task");
  assert(view.screen().includes(":New task  ·  0/0"), view.screen());
});

test("tabs that do not fit end in +N and carry (!) when a hidden tab is unreadable", async t => {
  const fx = await fixture(t);
  const session = createWorkbenchSession();
  for (let i = 1; i <= 5; i++) session.projects.push(await registerProject(fx, join(fx.dir, "harbour-planner-" + i), "HP" + i));
  session.projects.push(await brokenProject(fx));
  const view = ui(t, fx, { session });
  await until(() => /\+\d\(!\)/.test(view.pane.render(80)[1]), "marker with unreadable mark");
  const header = view.pane.render(80)[1];
  assert.match(header, /\+\d\(!\)/, header);
  assert(!header.includes("lost"), header);
  const hidden = Number(header.match(/\+(\d)/)[1]);
  const shown = (header.split("+")[0].match(/harbour-planner-\d|project|All/g) ?? []).length;
  assert.equal(shown + hidden, 8, header);
});

test("the project list marks a project that could not be read", async t => {
  const fx = await fixture(t);
  const lost = await brokenProject(fx);
  const list = await browse(fx.client, { ...listing, view: "Projects" });
  const words = Object.fromEntries(list.rows.filter(item => item.target.kind === "project").map(item => [item.project, item.chip.word]));
  assert.equal(words[lost], "Unreadable");
  assert.equal(words[fx.project], "");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("lost could not be read");
  view.send("p");
  await view.ready("Unreadable");
});

test("the palette tells projects of the same folder name apart", async t => {
  const fx = await fixture(t);
  await beaconProject(fx, "x", "XB");
  await beaconProject(fx, "y", "YB");
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send(":", ..."Project");
  const lines = view.screen().split("\n").filter(line => line.includes("Project  "));
  assert(lines.some(line => line.includes("Project  x/beacon")), view.screen());
  assert(lines.some(line => line.includes("Project  y/beacon")), view.screen());
});

test("every All Projects total keeps the count of unavailable projects", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await brokenProject(fx);
  for (const view of ["Needs you", "Decisions", "Tasks", "Flows"]) {
    const list = await browse(fx.client, { ...listing, view });
    assert.equal(list.unavailableProjects, 1, view);
  }
});

test("an unreadable project's tab offers no New task and N opens nothing", async t => {
  const fx = await fixture(t);
  const lost = await brokenProject(fx);
  const view = await projectTab(t, fx, lost);
  for (const key of ["1", "4"]) {
    view.send(key);
    await view.ready("lost could not be read");
    assert(!view.screen().includes("N new"), view.screen());
    view.send("?");
    assert(!view.screen().includes("New task"), view.screen());
    view.send("?");
    view.send("N");
    assert(view.screen().includes("lost could not be read"), view.screen());
    assert(!view.screen().includes("New task"), view.screen());
    assert(!view.screen().includes("Reading · try again"), view.screen());
  }
});

test("Needs you names an unreadable project in All Projects", async t => {
  const fx = await fixture(t);
  await brokenProject(fx);
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("lost could not be read");
  assert(!view.screen().includes("Nothing needs you right now"), view.screen());
});


test("a long state keeps the project label in All Projects", async t => {
  const fx = await fixture(t);
  for (const [parent, key] of [["x", "XB"], ["y", "YB"]]) {
    const path = await beaconProject(fx, parent, key);
    await startFlow(fx.client, path, "Survey run", "access-code");
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("await: access-code");
  const rows = view.pane.render(96).map(line => line.split("│")[1] ?? "").filter(left => left.includes("await:"));
  assert.equal(rows.length, 2, view.screen());
  assert(rows.some(line => line.includes("x/beacon")), view.screen());
  assert(rows.some(line => line.includes("y/beacon")), view.screen());
});

test("palette task entries name their project", async t => {
  const fx = await fixture(t);
  for (const [parent, key] of [["x", "XB"], ["y", "YB"]]) {
    const path = await beaconProject(fx, parent, key);
    await add(fx.client, path, "Survey run", { status: "in-progress" });
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send(":");
  await view.ready("XB-T-1  Survey run");
  const screen = view.screen();
  assert(/XB-T-1  Survey run.*x\/beacon/.test(screen), screen);
  assert(/YB-T-1  Survey run.*y\/beacon/.test(screen), screen);
});

const BLOB_BYTES = 300_000;

const sha = bytes => createHash("sha256").update(bytes).digest("hex");

async function uploadBlob(fx, bytes, name) {
  const { client, project } = fx;
  const { artifacts } = client;
  const begun = await artifacts.artifactUploadBeginJson(input(ArtifactService.methods.artifactuploadbegin.In,
    { project, name, filename: name, size: BigInt(bytes.length), sha256: sha(bytes) }));
  const half = bytes.length / 2;
  for (const offset of [0, half]) {
    const part = bytes.subarray(offset, offset + half);
    await artifacts.artifactUploadChunkJson(input(ArtifactService.methods.artifactuploadchunk.In,
      { project, upload: begun.upload.upload, offset: BigInt(offset), bytesBase64: part.toString("base64"), sha256: sha(part) }));
  }
  await artifacts.artifactUploadFinishJson(input(ArtifactService.methods.artifactuploadfinish.In,
    { project, upload: begun.upload.upload, size: BigInt(bytes.length), sha256: sha(bytes), author: owner }));
}

function corrupting(client, damage) {
  let reads = 0;
  const artifacts = new Proxy(client.artifacts, {
    get(target, prop) {
      if (prop !== "artifactReadJson") return typeof target[prop] === "function" ? target[prop].bind(target) : target[prop];
      return async (...args) => damage(await target.artifactReadJson(...args), ++reads);
    },
  });
  return new Proxy(client, { get: (target, prop) => prop === "artifacts" ? artifacts : target[prop] });
}

async function failedCopy(t, damage) {
  const fx = await fixture(t);
  const out = join(fx.dir, "out");
  await mkdir(out);
  await writeFile(join(out, "blob.bin"), "old");
  await uploadBlob(fx, randomBytes(BLOB_BYTES), "blob.bin");
  const view = ui(t, fx, { workingDirectory: () => out, client: signal => corrupting(fx.daemon.client(signal), damage) });
  await view.ready("Nothing needs you right now");
  view.send("6");
  await view.ready("blob.bin");
  view.send(enter);
  await view.ready("Location");
  view.send("s");
  await view.ready("Save to local path");
  view.send(save);
  await view.ready("Replaces the existing file");
  view.send(save);
  await until(() => !view.screen().includes("Replaces the existing file"), "copy submitted");
  await until(() => !view.screen().includes("Saving…"), "copy finished");
  return out;
}

test("a saved copy keeps the existing file when a later chunk fails", async t => {
  const out = await failedCopy(t, (part, read) => {
    if (read === 2) throw new Error("connection lost");
    return part;
  });
  assert.equal(await readFile(join(out, "blob.bin"), "utf8"), "old");
  assert.deepEqual(await readdir(out), ["blob.bin"]);
});

test("a saved copy keeps the existing file on a checksum mismatch", async t => {
  const out = await failedCopy(t, (part, read) => {
    if (read !== 1) return part;
    const bytes = Buffer.from(part.bytesBase64, "base64");
    bytes[0] ^= 0xff;
    return { ...part, bytesBase64: bytes.toString("base64") };
  });
  assert.equal(await readFile(join(out, "blob.bin"), "utf8"), "old");
  assert.deepEqual(await readdir(out), ["blob.bin"]);
});

const registeredPaths = async fx => (await fx.client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}))).projects;

async function registerThroughAlias(t) {
  const fx = await fixture(t);
  const real = join(fx.dir, "real");
  const alias = join(fx.dir, "alias");
  await mkdir(real);
  await symlink(real, alias);
  let closed = false;
  const view = ui(t, fx, { currentProject: () => undefined, workingDirectory: () => alias, done() { closed = true; } });
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("↵ open");
  view.send(end);
  await view.ready("Register project…");
  view.send(enter);
  await view.ready("Path");
  await saveReviewed(view);
  await until(() => /\[(real|alias)\]/.test(view.screen()), "tab opened");
  return { fx, view, alias, closed: () => closed };
}

test("Register opens the canonical path", async t => {
  const { fx, view, alias } = await registerThroughAlias(t);
  const [path] = (await registeredPaths(fx)).filter(item => item.endsWith("real"));
  assert(path, "project registered");
  assert(!view.session.projects.includes(alias), String(view.session.projects));
  assert(view.session.projects.includes(path), String(view.session.projects));
});

test("Backspace after Register returns instead of closing", async t => {
  const { view, closed } = await registerThroughAlias(t);
  view.send(back);
  await view.ready("Register project…");
  assert(!closed(), view.screen());
});

function eventOf(type, extra) {
  const plain = Object.fromEntries(["id", "eventId", "project", "taskId", "taskTitle", "taskType", "author", "revision", "recordedAt", "recordedDate",
    "description", "reason", "status", "previousStatus", "previousDisposition", "newStatus", "artifact", "originalOwner", "evidence", "workingRevision", "truncated",
    "cursor", "continuations", "title", "next", "payload"].map(key => [key, undefined]));
  return Event.fromPlain({ ...plain, type, taskId: "BCN-T-9", author: owner, ...extra });
}

test("an event without a target of its own reads as actor, verb and task", () => {
  const targeted = type => type === "status" || type.startsWith("artifact_") || type.startsWith("flow_pass_") || type.endsWith("link");
  const plain = Object.entries(EVENT_VERBS).filter(([type]) => !targeted(type) && type !== "flow_await" && type !== "created");
  assert(plain.length > 0);
  for (const [type, verb] of plain) assert.equal(eventSentence(eventOf(type)), "You " + verb + " BCN-T-9", type);
});

test("a link event names the side of the link it was and the daemon's aliases read alike", () => {
  assert.equal(eventSentence(eventOf("task_link")), "You linked BCN-T-9 to another task");
  assert.equal(eventSentence(eventOf("task_unlink")), "You unlinked BCN-T-9 from another task");
  assert.equal(eventSentence(eventOf("link")), eventSentence(eventOf("task_link")));
  assert.equal(eventSentence(eventOf("unlink")), eventSentence(eventOf("task_unlink")));
});

test("a status event reads from and to when both are known, to alone, or only that the status changed", () => {
  const sentence = extra => eventSentence(eventOf("status", extra));
  assert.equal(sentence({ previousStatus: "in-progress", newStatus: "blocked" }), "You changed status from In progress to Blocked on BCN-T-9");
  assert.equal(sentence({ newStatus: "blocked" }), "You changed status to Blocked on BCN-T-9");
  assert.equal(sentence({}), "You " + EVENT_VERBS.status + " BCN-T-9");
});

test("a file event names the file and reads on the task, or from it when the file was removed", () => {
  const artifact = new Artifact("/p", "BCN-T-9", "spec.pdf", 1n, "stored", "/p/spec.pdf", undefined, undefined, "spec.pdf",
    undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined);
  assert.equal(eventSentence(eventOf("artifact_add", { artifact })), "You " + EVENT_VERBS.artifact_add + " spec.pdf on BCN-T-9");
  assert.equal(eventSentence(eventOf("artifact_remove", { artifact })), "You " + EVENT_VERBS.artifact_remove + " spec.pdf from BCN-T-9");
});

test("a pass event names its key and one without a pass payload is refused", () => {
  assert.equal(eventSentence(eventOf("flow_pass_finish", { payload: new EventData_Pass("r2", 1n, "a1", undefined) })), "You finished pass r2 on BCN-T-9");
  assert.throws(() => eventSentence(eventOf("flow_pass_finish")), /Invalid pass event/);
});

test("the pass events of a real flow read with their keys", async t => {
  const fx = await fixture(t);
  const { task } = await startFlow(fx.client, fx.project, "Survey run");
  await fx.client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, {
    project: fx.project, task: task.id, author: owner, cap: 8n, used: 0n, deadline: undefined,
  }));
  const reserved = await fx.client.flows.flowPassReserveJson(input(FlowService.methods.flowpassreserve.In, {
    project: fx.project, task: task.id, author: owner, key: "scan", assignment: "Look",
  }));
  assert(reserved);
  const rows = (await browse(fx.client, { ...listing, view: "Timeline", project: fx.project })).rows;
  assert(rows.some(row => row.title.includes("started pass scan on " + task.id)), rows.map(row => row.title).join("\n"));
});

test("an agent's flow_await reads in the third person and a decision's creation reads asked", () => {
  const agent = new Author("agent", "codex", "s1");
  assert.equal(eventSentence(eventOf("flow_await", { author: agent })), "codex is waiting for a reply on BCN-T-9");
  assert.equal(eventSentence(eventOf("created", { taskType: "decision" })), "You asked BCN-T-9");
  assert.equal(eventSentence(eventOf("flow_pass_reserve", { payload: new EventData_Pass("r1", 1n, "a1", undefined) })), "You started pass r1 on BCN-T-9");
});

test("event details show the revision and the UTC time", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Lighthouse repair", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Lighthouse repair");
  view.send("3");
  await view.ready("created");
  view.send(enter);
  await view.ready("By");
  const screen = view.screen();
  assert(/Revision\s+r\d+/.test(screen), screen);
  assert(/Time \(UTC\)\s+\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/.test(screen), screen);
});

test("open decisions support editing tags without entering an answer", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Proceed?", { type: "decision", tags: ["api"] });
  const view = ui(t, fx);
  await view.ready("w answer");
  view.send("e", ...Array(4).fill("\t"));
  assert.match(view.screen(), /Edit task.*Tags/);
  view.send(...", #UX", save);
  assert.match(view.screen(), /Tags: #api #ux/);
  view.send(save);
  await view.ready("Saved " + task.id);
  await view.ready("#api #ux");
  assert(view.screen().includes("w answer"));
});

test("the search sheet shows the closed state when the Closed status is chosen", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("/");
  view.send(..."Pearl", enter);
  await view.ready("Pearl");
  view.choose("Filters");
  view.send("\t", right, "\t", "\t");
  await view.ready("Status");
  assert(view.screen().includes("Closed state: Closed hidden"), view.screen());
  view.send(left, " ");
  assert(view.screen().includes("Closed state: Closed shown"), view.screen());
});

test("a search without a match names the filters that widen it", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("/");
  view.send(..."Zzzzq", enter);
  await view.ready("No match");
  const screen = view.screen();
  const message = screen.split("\n").find(line => line.includes("No match"));
  assert(message, screen);
  for (const control of ["closed state", "type", "status", "field", "tag", "mode"]) assert(message.includes(control), control + "\n" + message);
  assert(!screen.includes("No items in this view"), screen);
});

test("the task detail's decision line uses the status word", async t => {
  const fx = await fixture(t);
  const root = await add(fx.client, fx.project, "Root", { status: "in-progress" });
  await add(fx.client, fx.project, "Which?", { parent: root.id, type: "decision", options: ["a", "b"] });
  const rows = (await browse(fx.client, { ...listing, project: fx.project })).rows;
  const detail = await inspect(fx.client, rows.find(row => row.id === root.id), false);
  const line = JSON.stringify(detail.sections.find(section => section.label === "Decision"));
  assert(line.includes("? Open"), line);
  assert(!/  open  /.test(line), line);
});

test("offline hides write entries and Ctrl+S explains itself and stores nothing", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("N");
  await view.ready("New task");
  view.send(..."Offline note");
  view.pane.setOnline(false);
  view.send(save);
  const screen = view.screen();
  assert(screen.includes("Offline · cannot save"), screen);
  assert.equal((await browse(fx.client, { ...initialRoute(fx.project), view: "Timeline" })).rows.some(row => row.title.includes("Offline note")), false);
  const other = ui(t, fx, { online: false });
  other.send(":");
  await other.ready("Timeline");
  const palette = other.screen();
  assert(!palette.includes("Register project"), palette);
  assert(!palette.includes("New task"), palette);
});

test("the staged-choice footer offers w", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which?", { type: "decision", options: ["north", "south"] });
  const view = ui(t, fx);
  await view.ready("Which?");
  view.send(enter);
  await view.ready("north");
  view.send("1");
  await view.ready("⌃S review");
  assert(view.screen().includes("w answer"), view.screen());
  assert(!view.screen().includes("a draft"), view.screen());
  view.send("w");
  await view.ready("Write answer");
});

test("a partial search names the unreadable project", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await brokenProject(fx);
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Pearl");
  view.send("/");
  view.send(..."Pearl", enter);
  await view.ready("Partial search");
  const line = view.screen().split("\n").find(row => row.includes("Partial search"));
  assert(line.includes("lost"), view.screen());
});

test("project files list task files with their owner", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const link = (name, taskId) => fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, task: taskId, author: owner, name, location: "https://example.org/" + name }));
  await link("project-spec", undefined);
  await link("task-notes", task.id);
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("project-spec");
  const screen = view.screen();
  assert(screen.includes("task-notes"), screen);
  assert(screen.includes("Project"), screen);
  assert(screen.includes(task.id), screen);
});

test("flow labels are capitalised", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Pearl", "crew");
  const rows = (await browse(fx.client, { ...listing, view: "Flows", project: fx.project })).rows;
  const detail = await inspect(fx.client, rows[0], false);
  const labels = detail.sections.map(section => section.label);
  assert(labels.includes("Checkpoint"), labels.join(","));
  assert(!labels.includes("checkpoint"), labels.join(","));
});

test("the review heading does not repeat the path", async t => {
  const fx = await fixture(t);
  const directory = join(fx.dir, "zzuniq");
  await mkdir(directory);
  const view = ui(t, fx, { currentProject: () => undefined, workingDirectory: () => directory });
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("↵ open");
  view.send(end);
  await view.ready("Register project…");
  view.send(enter);
  await view.ready("Path");
  view.send(save);
  await view.ready("Review");
  const count = view.screen().split("zzuniq").length - 1;
  assert.equal(count, 1, view.screen());
});

test("long project labels keep the project key", async t => {
  const fx = await fixture(t);
  for (const parent of ["alphabetical", "gammadelta"]) {
    const path = await registerProject(fx, join(fx.dir, parent, "harbour"), parent.slice(0, 3).toUpperCase());
    await startFlow(fx.client, path, "Survey run", "access-code");
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("◐ await");
  const rows = view.pane.render(96).map(line => line.split("│")[1] ?? "").filter(left => left.includes("await:"));
  assert.equal(rows.length, 2, view.screen());
  assert(rows.some(left => left.includes("  alp…/harbour  ")), rows.join("\n"));
  assert(rows.some(left => left.includes("  gam…/harbour  ")), rows.join("\n"));
});

async function ledgerMoved(fx) {
  const lost = join(fx.dir, "ledgerless");
  await mkdir(lost);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("LEDG", lost));
  await add(fx.client, lost, "Hidden", { status: "in-progress" });
  await rename(join(lost, ".ori"), join(lost, ".ori-away"));
  return lost;
}

test("a moved ledger folder reads as unreadable in its tab", async t => {
  const fx = await fixture(t);
  const lost = await ledgerMoved(fx);
  const view = await projectTab(t, fx, lost);
  await until(() => view.screen().includes("ledgerless could not be read"), "unreadable text");
  assert(view.screen().split("\n")[1].includes("ledgerless (!)"), view.screen());
  for (const key of ["1", "4"]) {
    view.send(key);
    await view.ready("ledgerless could not be read");
    const screen = view.screen();
    assert(screen.includes("ledgerless could not be read"), key + "\n" + screen);
    assert(screen.includes("r retry"), key + "\n" + screen);
    assert(!screen.includes("Nothing needs you right now") && !screen.includes("No items in this view"), key + "\n" + screen);
  }
});

test("a moved ledger folder reads as unreadable in All Projects", async t => {
  const fx = await fixture(t);
  await ledgerMoved(fx);
  const view = ui(t, fx, { currentProject: () => undefined });
  for (const key of ["1", "4"]) {
    view.send(key);
    await view.ready("could not be read");
    const screen = view.screen();
    assert(screen.includes("could not be read") && screen.includes("r retry"), key + "\n" + screen);
    assert(!screen.includes("Nothing needs you right now") && !screen.includes("No items in this view"), key + "\n" + screen);
  }
});

test("single-project file rows keep owner, kind, revision, age and size", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  for (const [name, taskId] of [["project-spec.bin", undefined], ["task-notes.bin", task.id]]) {
    await fx.client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
      project: fx.project, task: taskId, author: owner, name, filename: name, bytesBase64: Buffer.from("twelve bytes").toString("base64"),
    }));
  }
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("task-notes.bin");
  for (const width of [130, 80]) {
    const lines = view.pane.render(width).map(line => line.replace(/^│ ?/, ""));
    for (const owner of ["Project", task.id]) {
      const row = lines.find(line => line.includes("stored") && line.includes(owner));
      assert(row, owner + " " + width + "\n" + lines.join("\n"));
      assert(/r\d+/.test(row) && /(ago|now)/.test(row) && /\d+ B/.test(row), width + " " + row);
      assert.equal(row.split(task.id).length - 1, owner === task.id ? 1 : 0, width + " " + row);
    }
  }
});

async function saveSmall(t, fx, out, name, mutate) {
  await mkdir(out, { recursive: true });
  await fx.client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
    project: fx.project, author: owner, name, filename: name, bytesBase64: Buffer.from("fresh bytes").toString("base64"),
  }));
  await mutate();
  const view = ui(t, fx, { workingDirectory: () => out });
  await view.ready("Nothing needs you right now");
  view.send("6");
  await view.ready(name);
  view.send(enter);
  await view.ready("Location");
  view.send("s");
  await view.ready("Save to local path");
  view.send(save);
  await view.ready("Review");
  return view;
}

test("a local copy error shows its text and keeps writes enabled", async t => {
  const fx = await fixture(t);
  const out = join(fx.dir, "readonly");
  const view = await saveSmall(t, fx, out, "blob.bin", () => chmod(out, 0o555));
  t.after(() => chmod(out, 0o755).catch(error => assert.equal(error.code, "ENOENT")));
  view.send(save);
  await until(() => /EACCES|permission denied/i.test(view.screen()), "local error shown");
  assert(!view.screen().includes("Delivery uncertain"), view.screen());
  assert.equal(view.session.uncertain, undefined);
});

test("a copy falls back to exclusive create when links are unsupported", async t => {
  const fx = await fixture(t);
  const dir = join(fx.dir, "fallback");
  await mkdir(dir);
  const partial = join(dir, ".p.partial"), target = join(dir, "t.bin");
  await writeFile(partial, "verified");
  const unsupported = async () => { throw Object.assign(new Error("no links"), { code: "EPERM" }); };
  await publishCopy(partial, target, false, unsupported);
  assert.equal(await readFile(target, "utf8"), "verified");
  await writeFile(partial, "other");
  await assert.rejects(publishCopy(partial, target, false, unsupported), { code: "EEXIST" });
  assert.equal(await readFile(target, "utf8"), "verified");
});

test("replacing a symlink writes through and keeps the target mode", async t => {
  const fx = await fixture(t);
  const out = join(fx.dir, "linked");
  const real = join(fx.dir, "real-target.bin");
  const view = await saveSmall(t, fx, out, "blob.bin", async () => {
    await writeFile(real, "old");
    await chmod(real, 0o640);
    await symlink(real, join(out, "blob.bin"));
  });
  view.send(save);
  await until(async () => (await readFile(real, "utf8")) === "fresh bytes", "target replaced");
  assert((await lstat(join(out, "blob.bin"))).isSymbolicLink());
  assert.equal((await stat(real)).mode & 0o777, 0o640);
});

test("a shortened wait state keeps the key whole", async t => {
  const fx = await fixture(t);
  for (const [parent, key, wait] of [["x", "XB", "access-code"], ["y", "YB", "access-card"]]) {
    const path = await beaconProject(fx, parent, key);
    await startFlow(fx.client, path, "Survey run", wait);
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("◐ Waiting");
  const left = view.pane.render(96).map(line => line.split("│")[1] ?? "").filter(text => text.includes("T-1"));
  assert(left.some(text => text.includes("await: access-code")), left.join("\n"));
  assert(left.some(text => text.includes("await: access-card")), left.join("\n"));
});

test("a descendant's archive event names its own task", () => {
  const event = type => eventOf(type, { taskId: "BCN-T-9", payload: new EventData_Archive("BCN-T-8", undefined) });
  assert.equal(eventSentence(event("archive")), "You archived BCN-T-9");
  assert.equal(eventSentence(event("branch_archive")), "You archived BCN-T-9");
});

test("the page after Register lists project labels, not full paths", async t => {
  const { fx, view } = await registerThroughAlias(t);
  await view.ready("Register project…");
  const left = view.screen().split("\n").map(line => line.split("│")[1] ?? "").join("\n");
  assert(!/\/(private|var)\//.test(left), view.screen());
  assert(left.includes("real"), view.screen());
});
