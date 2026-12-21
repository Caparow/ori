import assert from "node:assert/strict";
import { Author, input, TaskService } from "ori-api";
import { createWorkbench, createWorkbenchSession } from "../dist/ui/index.js";
import { until } from "../../tests/fixture.mjs";

export const owner = new Author("owner", undefined, undefined);

export async function add(client, project, title, extra) {
  return (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
    project, title, type: "task", author: owner, ...extra,
  }))).task;
}

export function ui(t, fx, overrides) {
  const theme = { fg: (_, text) => text, bg: (_, text) => text, bold: text => text };
  const tui = { terminal: { rows: 32 }, requestRender() {} };
  const session = createWorkbenchSession();
  const pane = createWorkbench({
    session, client: signal => fx.daemon.client(signal),
    suggestedProject: () => fx.project, theme, tui, online: true, done: () => pane.dispose(), ...overrides,
  });
  t.after(() => pane.dispose());
  const screen = () => pane.render(106).join("\n");
  async function ready(text) {
    try {
      await until(() => !screen().includes("Loading…") && screen().includes(text), text);
    } catch (error) {
      assert.fail(error.message + "\n" + screen());
    }
  }
  function send(...keys) {
    for (const key of keys) pane.handleInput(key);
  }
  return { pane, tui, session, screen, ready, send };
}
