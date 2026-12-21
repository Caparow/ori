import assert from "node:assert/strict";
import test from "node:test";
import { Failure, pages, Refusal } from "ori-api";

test("empty intermediate pages preserve cursors", async () => {
  const calls = [];
  const result = await pages(async cursor => {
    calls.push(cursor);
    return cursor ? { nextCursor: undefined, items: [2] } : { nextCursor: "after", items: [] };
  });
  assert.deepEqual(calls, [undefined, "after"]);
  assert.deepEqual(result.flatMap(page => page.items), [2]);
});

test("a stale cursor discards the earlier pages before restarting", async () => {
  let generation = 0;
  const result = await pages(async cursor => {
    if (!cursor) return { nextCursor: "after", items: [++generation] };
    if (generation === 1) throw new Refusal(new Failure("cursor_stale", "changed", "restart", undefined), 409);
    return { nextCursor: undefined, items: [3] };
  });
  assert.deepEqual(result.flatMap(page => page.items), [2, 3]);
});

test("a second stale cursor propagates after a single restart", async () => {
  const calls = [];
  const stale = new Refusal(new Failure("cursor_stale", "changed", "restart", undefined), 409);
  await assert.rejects(pages(async cursor => {
    calls.push(cursor);
    if (calls.length > 4) assert.fail("Unexpected second restart");
    if (cursor) throw stale;
    return { nextCursor: "after" };
  }), error => error === stale);
  assert.deepEqual(calls, [undefined, "after", undefined, "after"]);
});
