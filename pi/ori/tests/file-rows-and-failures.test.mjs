import assert from "node:assert/strict";
import test from "node:test";
import { chmod, mkdir, mkdtemp, rename, rm } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { input, ArtifactService, Refusal } from "ori-api";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { add, beaconProject, enter, listPane, save, owner, registerProject, startFlow, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

const addFile = (client, project, name, task) => client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
  project, task, author: owner, name, filename: name, bytesBase64: Buffer.from("twelve bytes").toString("base64"),
}));

test("the Files preview names the selected file", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "Pier map", location: "https://example.invalid/map.pdf" }));
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("Pier map");
  const reader = view.screen().split("\n").map(line => line.split(" │ ")[1] ?? "").join("\n");
  assert(reader.includes("Pier map"), view.screen());
});

// Project-level file rows keep their size at split widths.
test("project-level file rows keep their size at split widths", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await addFile(fx.client, fx.project, "project-spec.bin", undefined);
  await addFile(fx.client, fx.project, "task-notes.bin", task.id);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "outside-spec", location: "https://example.invalid/spec.pdf" }));
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("task-notes.bin");
  for (const width of [130, 100]) {
    const lines = listPane(view, width);
    const stored = lines.find(line => line.includes("Project") && line.includes("stored"));
    assert(stored && stored.includes("12 B"), width + "\n" + lines.join("\n"));
    const linked = lines.find(line => line.includes("Project") && line.includes("linked"));
    assert(linked && !linked.includes("Unknown") && linked.includes("—"), width + "\n" + lines.join("\n"));
    if (width > 100) assert(/r\d+/.test(linked), width + "\n" + lines.join("\n"));
  }
});

// A linked file has no size and shows a dash; every field of a file row starts at the same cell as in the other rows.
test("file rows keep their columns when a size is missing", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await addFile(fx.client, fx.project, "project-spec.bin", undefined);
  await addFile(fx.client, fx.project, "task-notes.bin", task.id);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "outside-spec", location: "https://example.invalid/spec.pdf" }));
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("task-notes.bin");
  for (const width of [106, 130]) {
    const lines = listPane(view, width).filter(line => /(stored|linked)\s+r\d+/.test(line));
    assert.equal(lines.length, 3, width + "\n" + listPane(view, width).join("\n"));
    const columns = lines.map(line => line.search(/ r\d+ /));
    assert.equal(new Set(columns).size, 1, width + "\n" + lines.join("\n"));
    assert(lines.some(line => line.includes("linked") && line.trimEnd().endsWith("—")), width + "\n" + lines.join("\n"));
  }
});

// A shortened wait state shortens the project label before it cuts the wait key.
test("wait keys stay whole in a 117-column pane", async t => {
  const fx = await fixture(t);
  for (const [parent, key, wait] of [["x", "BCNX", "access-code"], ["y", "BCNY", "access-card"]]) {
    await startFlow(fx.client, await beaconProject(fx, parent, key), "Survey run", wait);
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("◐ await");
  // The two labels share the key "beacon", so each stays whole; the wait key gives way at 117 columns.
  for (const width of [117, 124]) {
    const lines = listPane(view, width);
    assert(lines.some(line => line.includes("x/beacon") && line.includes("await: access-c")), width + "\n" + lines.join("\n"));
    assert(lines.some(line => line.includes("y/beacon") && line.includes("await: access-c")), width + "\n" + lines.join("\n"));
  }
  const wide = listPane(view, 124);
  assert(wide.some(line => line.includes("await: access-code")) && wide.some(line => line.includes("await: access-card")), wide.join("\n"));
});

// A failed list read says what failed. The client is stubbed with the error the daemon returns.
function failing(fx, failure, status) {
  const stub = service => new Proxy(service, {
    get: (target, name) => typeof target[name] !== "function" ? target[name]
      : name === "projectListJson" ? target[name].bind(target) : async () => { throw new Refusal(failure, status); },
  });
  return signal => {
    const client = fx.daemon.client(signal);
    return new Proxy(client, { get: (target, name) => typeof target[name] === "object" ? stub(target[name]) : target[name] });
  };
}

test("a missing ledger reads as a project that could not be read", async t => {
  const fx = await fixture(t);
  const failure = { code: "project_unavailable", message: "Cannot read the project: the folder is missing", fix: "Restore the folder" };
  const view = ui(t, fx, { client: failing(fx, failure, 503) });
  await until(() => view.screen().includes("could not be read"), "project failure");
  const screen = view.screen();
  const text = listPane(view, 106).join(" ").replace(/\s+/g, " ");
  assert(text.includes("project could not be read Cannot read the project: the folder is missing"), screen);
  assert(text.includes("r retry") && screen.includes("project (!)"), screen);
  assert(!screen.includes("Nothing needs you right now"), screen);
});

test("any other failed read reads as a view that could not be loaded", async t => {
  const fx = await fixture(t);
  const failure = { code: "internal", message: "Ledger query failed", fix: "Check the daemon log" };
  const view = ui(t, fx, { client: failing(fx, failure, 400) });
  await until(() => view.screen().includes("could not be loaded"), "view failure");
  const screen = view.screen();
  const text = listPane(view, 106).join(" ").replace(/\s+/g, " ");
  assert(text.includes("Needs you could not be loaded Ledger query failed"), screen);
  assert(text.includes("r retry"), screen);
  assert(!screen.includes("(!)") && !screen.includes("could not be read"), screen);
  assert(!screen.includes("Nothing needs you right now"), screen);
});

// Narrow rows keep the owner and the kind of a project-level file.
test("narrow project-level file rows keep owner and kind", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  await addFile(fx.client, fx.project, "project-spec.bin", undefined);
  await addFile(fx.client, fx.project, "task-notes.bin", task.id);
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("6");
  await view.ready("task-notes.bin");
  const lines = view.pane.render(60);
  const project = lines.find(line => line.includes("project-spec.bin"));
  assert(project && project.includes("Project") && project.includes("stored"), lines.join("\n"));
  const task_ = lines.find(line => line.includes("task-notes.bin"));
  assert(task_ && task_.includes("stored"), lines.join("\n"));
});

// The projects page shows each label once.
test("the projects page shows each label once", async t => {
  const fx = await fixture(t);
  await beaconProject(fx, "x", "XB");
  await beaconProject(fx, "y", "YB");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("Register project…");
  const lines = listPane(view, 106).filter(line => line.includes("beacon"));
  assert.equal(lines.length, 2, lines.join("\n"));
  for (const line of lines) assert.equal(line.split("beacon").length - 1, 1, line);
});

// A local write error names the path the user typed.
test("a local copy error names the typed path, not the partial file", async t => {
  const fx = await fixture(t);
  const root = await mkdtemp(join(tmpdir(), "o-"));
  const out = join(root, "ro");
  await mkdir(out);
  t.after(async () => {
    await chmod(out, 0o755);
    await rm(root, { recursive: true });
  });
  await addFile(fx.client, fx.project, "blob", undefined);
  await chmod(out, 0o555);
  const view = ui(t, fx, { workingDirectory: () => out });
  await view.ready("Nothing needs you right now");
  view.send("6");
  await view.ready("blob");
  view.send(enter);
  await view.ready("Location");
  view.send("s");
  await view.ready("Save to local path");
  view.send(save);
  await view.ready("Review");
  view.send(save);
  await until(() => /EACCES|permission denied/i.test(view.screen()), "local error shown");
  const message = view.screen().split("\n").find(line => /EACCES|permission denied/i.test(line));
  assert(message.includes(join(out, "blob")), message);
  assert(!message.includes(".partial"), message);
});

// An invalid search pattern shows its refusal and no "No match" advice.
test("an invalid search pattern shows its refusal without the no-match advice", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Pearl");
  view.send("/", ..."Pearl", enter);
  await view.ready("Pearl · closed shown");
  view.choose("Filters");
  view.send("\x1b[C", "\x1b[C", save);
  view.send("/", ..."(", enter);
  await until(() => view.screen().includes("invalid search expression"), "refusal shown");
  assert(!view.screen().includes("No match"), view.screen());
});

// The failure block puts `r retry` on its own line, whatever the length of the path in the daemon's reason.
async function longPathLedgerMoved(fx) {
  const lost = join(fx.dir, "a".repeat(40), "b".repeat(40), "ledgerless");
  await registerProject(fx, lost, "LEDG");
  await add(fx.client, lost, "Hidden", { status: "in-progress" });
  await rename(join(lost, ".ori"), join(lost, ".ori-away"));
  return lost;
}

function assertRetryOnItsOwnLine(view, where) {
  const lines = listPane(view, 106).map(line => line.trim());
  const rules = lines.map((line, index) => /^─+$/.test(line) ? index : -1).filter(index => index >= 0);
  const shown = lines.slice(rules[0] + 1, rules[1]).filter(Boolean);
  assert.equal(shown.at(-1), "r retry", where + "\n" + lines.join("\n"));
}

test("failure block keeps r retry on its own line for a long project path", async t => {
  const fx = await fixture(t);
  const lost = await longPathLedgerMoved(fx);
  const session = createWorkbenchSession();
  session.projects.push(lost);
  const view = ui(t, fx, { session });
  await view.ready("Nothing needs you right now");
  view.send("\t");
  await until(() => view.screen().includes("ledgerless could not be read"), "failure text");
  for (const key of ["1", "4"]) {
    view.send(key);
    await view.ready("ledgerless could not be read");
    assertRetryOnItsOwnLine(view, "tab view " + key);
  }
  const all = ui(t, fx, { currentProject: () => undefined });
  await until(() => all.screen().includes("could not be read"), "all projects failure");
  assertRetryOnItsOwnLine(all, "all projects");
});

test("failure block of another error keeps r retry on its own line", async t => {
  const fx = await fixture(t);
  const failure = { code: "internal", message: "Ledger query failed at " + "/very/long/".repeat(9) + "file", fix: "Check the daemon log" };
  const view = ui(t, fx, { client: failing(fx, failure, 400) });
  await until(() => view.screen().includes("could not be loaded"), "view failure");
  assertRetryOnItsOwnLine(view, "other error");
});
