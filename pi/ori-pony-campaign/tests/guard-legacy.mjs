import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import test from "node:test";
import { Author, BaboonBinReader, BaboonCodecContext, FlowService, input, TaskService } from "ori-api";
import { call, profile, required, worker } from "../../tests/campaign-sdk.mjs";
import { fixture, fixtureWithBinary, until } from "../../tests/fixture.mjs";

// Only the mutation endpoint changes. Both daemons can see the same registered ledger.
async function setup(t) {
  const fx = await fixture(t);
  const { project, client } = fx;
  const legacy = await fixtureWithBinary(t, required("ORI_LEGACY_BIN"), project);
  const author = new Author("owner", undefined, undefined);
  const task = (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project, title: "Compatibility", type: "task", author }))).task.id;
  const fields = { project, task, author };
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, fields));
  await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { ...fields, used: 0n, cap: 2n }));
  const status = async c => (await c.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task }))).flow;
  const original = await status(client);
  assert(original.flowStartEvent);
  assert.equal((await status(legacy.client)).flowStartEvent, undefined);
  const route = { reserve: "new", finish: "new", writes: [] };
  const errors = [];
  const proxy = createServer(async (req, res) => {
    try {
      const op = req.url === "/api/FlowService/flowPassReserve" ? "reserve" :
        req.url === "/api/FlowService/flowPassFinish" ? "finish" : undefined;
      const chunks = [];
      for await (const chunk of req) chunks.push(chunk);
      const body = Buffer.concat(chunks);
      const destination = op && route[op];
      if (destination === "unknown") {
        route.writes.push({ op, body });
        res.writeHead(503).end();
        return;
      }
      const origin = destination === "legacy" ? legacy.origin : fx.origin;
      const upstream = await fetch(origin + req.url, { method: req.method, body, headers: { "Content-Type": req.headers["content-type"] } });
      const response = Buffer.from(await upstream.arrayBuffer());
      if (op) route.writes.push({ op, body, status: upstream.status, type: req.headers["content-type"] });
      res.writeHead(upstream.status, { "Content-Type": upstream.headers.get("content-type") }).end(response);
    } catch (error) {
      errors.push(error);
      res.writeHead(500).end();
    }
  });
  proxy.listen(0, "127.0.0.1");
  await once(proxy, "listening");
  t.after(() => { proxy.closeAllConnections(); proxy.close(); assert.deepEqual(errors, []); });
  const sdk = await profile(t, { ...fx, port: String(proxy.address().port) });
  return { sdk, route, original, flow: () => status(client), link: "/ori-campaign " + task + " --passes" };
}

for (const op of ["reserve", "finish"]) for (const retry of [false, true]) {
  test(`legacy daemon refuses ${op} after guarded preflight${retry ? " and two unknown replies" : ""}`, async t => {
    const { sdk, route, original, flow, link } = await setup(t);
    const manager = sdk.fresh();
    route[op] = retry ? "unknown" : "legacy";
    const attempts = () => route.writes.filter(write => write.op === op);
    await sdk.run(manager, sdk.adapterFirst, undefined, async ({ command, prompt, feed, session }) => {
      await prompt("Save session");
      await command(link);
      const runs = feed("ponygirls-subagents:runs-v1");
      const before = runs.watermark();
      await prompt("Delegate", call("dispatch", "spawn_agent", {
        task_name: "reader", message: "Private read", profile: "reader", notify: "none", model: worker,
      }));
      const result = session.messages.find(m => m.role === "toolResult" && m.toolCallId === "dispatch");
      assert.equal(result.isError, op === "reserve");
      if (op === "reserve") assert.equal(runs.watermark(), before);
      await until(() => attempts().length === 1, "guarded request reached the selected endpoint");
      if (retry) {
        await command("/ori-campaign retry");
        route[op] = "legacy";
        await command("/ori-campaign retry");
      }
      const last = attempts().at(-1);
      assert.equal(last.status, 400);
      assert.equal(last.type, "application/octet-stream");
      assert.equal(attempts().length, retry ? 3 : 1);
      for (const attempt of attempts()) assert.deepEqual(attempt.body, last.body);
      const type = op === "reserve" ? FlowService.methods.flowpassreserve.In : FlowService.methods.flowpassfinish.In;
      const reader = new BaboonBinReader(last.body);
      const payload = type.binCodec().decode(BaboonCodecContext.Compact, reader);
      assert.equal(reader.remaining(), 0);
      assert.equal(payload.ifFlowStartEvent, original.flowStartEvent);
      const current = await flow();
      if (op === "reserve") assert.deepEqual(current, original);
      else {
        assert.equal(current.budget.used, 1n);
        assert.deepEqual(current.openPasses.map(pass => pass.key), [payload.key]);
      }
      const held = await command("/ori-campaign");
      assert(held.includes(payload.key), held);
    });
    route[op] = "new";
    const prior = await flow();
    await sdk.run(sdk.open(manager.getSessionFile()), sdk.nativeFirst, undefined, async ({ command }) => {
      await command(link);
      await command("/ori-campaign retry");
      assert.equal(attempts().length, retry ? 3 : 1);
      assert.deepEqual(await flow(), prior);
    });
  });
}
