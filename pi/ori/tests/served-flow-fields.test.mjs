import assert from "node:assert/strict";
import test from "node:test";
import { browse, initialRoute, inspect } from "../dist/ui/browse.js";
import { NO_FLOW } from "../dist/ui/vocabulary.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, startFlow } from "./ui-support.mjs";

function refusingFlowListOfEveryState(client) {
  const flows = new Proxy(client.flows, {
    get: (target, name) => name === "flowListJson"
      ? request => {
        if (request.state === undefined) throw new Error("flow_list of every state was read");
        return target.flowListJson(request);
      }
      : target[name].bind(target),
  });
  return new Proxy(client, { get: (target, name) => name === "flows" ? flows : target[name] });
}

test("blocked attention rows and search hits take their flow state from the served item", async t => {
  const fx = await fixture(t);
  const flowing = await startFlow(fx.client, fx.project, "Pearl flowing", "review");
  await add(fx.client, fx.project, "Pearl stuck", { status: "blocked" });
  const client = refusingFlowListOfEveryState(fx.client);
  const needs = await browse(client, { ...initialRoute(fx.project), view: "Needs you" });
  const stuck = needs.rows.find(item => item.title === "Pearl stuck");
  assert.equal(stuck.section, "Blocked");
  assert.equal(stuck.flow, NO_FLOW);
  const found = await browse(client, { ...initialRoute(fx.project), view: "Search", query: "Pearl" });
  const hit = id => found.rows.find(item => item.id === id && item.target.kind === "hit");
  assert.equal(hit(flowing.task.id).flow, "waiting");
  assert.equal(found.rows.filter(item => item.target.kind === "hit" && item.section.startsWith("Tasks")).every(item => item.flow !== undefined), true);
});

function noFlowList(client, calls) {
  const flows = new Proxy(client.flows, {
    get: (target, name) => {
      if (name === "flowListJson") return () => { throw new Error("flow_list was read"); };
      if (name === "flowStatusJson") return request => { calls.push(request); return target.flowStatusJson(request); };
      return target[name].bind(target);
    },
  });
  return new Proxy(client, { get: (target, name) => name === "flows" ? flows : target[name] });
}

test("the task detail reads the flow status without listing the project's flows", async t => {
  const fx = await fixture(t);
  const waiting = await startFlow(fx.client, fx.project, "Waiting task", "review");
  await add(fx.client, fx.project, "Plain task", { status: "in-progress" });
  const list = await browse(fx.client, { ...initialRoute(fx.project), view: "Tasks" });
  const rowOf = title => list.rows.find(item => item.title === title);
  const calls = [];
  const client = noFlowList(fx.client, calls);
  const flowLine = detail => detail.sections.find(section => section.label === "Flow");

  const served = await inspect(client, rowOf("Waiting task"), false);
  assert.equal(flowLine(served).chip.word, "Waiting");
  assert(served.sections.some(section => section.label === "Waiting for"));
  assert.equal(calls.length, 1);

  const unserved = await inspect(client, { ...rowOf("Waiting task"), flow: undefined }, false);
  assert.equal(flowLine(unserved).chip.word, "Waiting");

  calls.length = 0;
  const plain = await inspect(client, rowOf("Plain task"), false);
  assert.equal(flowLine(plain), undefined);
  assert.equal(calls.length, 0);
  assert(waiting);
});

test("task rows take their flow state from the served row, without a flow_list read", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Waiting task", "review");
  await add(fx.client, fx.project, "Plain task", { status: "planned" });
  const list = await browse(refusingFlowListOfEveryState(fx.client), { ...initialRoute(fx.project), view: "Tasks" });
  const byTitle = Object.fromEntries(list.rows.map(item => [item.title, item.flow]));
  assert.equal(byTitle["Waiting task"], "waiting");
  assert.equal(byTitle["Plain task"], NO_FLOW);
});
