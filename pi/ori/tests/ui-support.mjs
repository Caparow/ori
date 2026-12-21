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
  const identity = text => text;
  const theme = { fg: (_, text) => text, bg: (_, text) => text, bold: identity, italic: identity, underline: identity, strikethrough: identity };
  const tui = { terminal: { rows: 32 }, requestRender() {} };
  const session = createWorkbenchSession();
  let size = overrides?.size ?? "maximized";
  const controller = createWorkbench({
    toggleSize() {
      view.dispose();
      size = size === "inline" ? "maximized" : "inline";
      view = controller.view(size);
    },
    session, client: signal => fx.daemon.client(signal),
    currentProject: () => fx.project, theme, tui, online: true, done: () => pane.dispose(), ...overrides,
  });
  let view = controller.view(size);
  const pane = {
    ...controller,
    render: width => view.render(width),
    handleInput: data => view.handleInput(data),
    handleMouse: event => view.handleMouse(event),
  };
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
