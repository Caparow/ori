import assert from "node:assert/strict";
import test from "node:test";
import { Form, FilterForm } from "../dist/ui/form.js";
import { startDraft } from "../dist/ui/edit.js";
import { down, up, enter, fakeTheme, tab, left, right } from "./ui-support.mjs";

const theme = fakeTheme("plain");
const tui = { terminal: { rows: 30 }, requestRender() {} };
const paste = "\x1b[200~a\r\nb\rc\nd\x1b[201~";
const choices = ["a", "b"].map(value => ({ label: value, value }));

for (const kind of ["line", "choice", "multiline", "multiple"]) {
  for (const sheet of [false, true]) {
    if (sheet && kind === "multiline" || !sheet && kind === "multiple") continue;
    for (const position of [0, 1, 2]) test((sheet ? "Filters " : "Form ") + kind + " at " + position, () => {
      const multiline = kind === "multiline";
      const multiple = kind === "multiple";
      const choice = multiple || kind === "choice";
      const fields = [0, 1, 2].map(i => ({ label: String(i), multiline, multiple, value: "a", choices: choice ? choices : undefined }));
      const draft = { action: "Test", fields, dirty: false };
      const form = sheet ? new FilterForm(theme, draft) : new Form(tui, theme, draft);
      const send = (...keys) => keys.forEach(key => form.handleInput(key));
      for (let i = 0; i < position; i++) send(tab);
      const field = fields[position];
      send(up);
      assert.equal(form.position, multiline ? position : (position + 2) % 3);
      send(down);
      assert.equal(form.position, position);
      send(left, right);
      if (choice) {
        assert.equal(field.value, "a");
        send(right);
        if (multiple) assert.equal(field.cursor, 1);
        else assert.equal(field.value, "b");
      } else {
        send(paste);
        assert.equal(field.value, multiline ? "aa\nb\nc\nd" : "aa b c d");
      }
      send(enter);
      assert.equal(form.position, multiline ? position : Math.min(2, position + 1));
      assert.equal(field.value.endsWith("\n"), multiline);
    });
  }
}

test("stored line breaks survive edits of another field", () => {
  const draft = startDraft("New task", "/one", undefined, []);
  draft.fields[0].value = "a\nb";
  const form = new Form(tui, theme, draft);
  form.handleInput(down);
  assert.equal(form.position, 0);
  form.handleInput(tab);
  form.handleInput("!");
  assert.equal(draft.fields[0].value, "a\nb");
  assert.equal(form.position, 1);
  assert.equal(draft.fields[1].value, "!");
  assert.equal(draft.fields[1].multiline, true);
});

test("a bracketed paste can cross input chunks", () => {
  const draft = startDraft("New task", "/one", undefined, []);
  const form = new Form(tui, theme, draft);
  for (const data of ["\x1b[200~one", "\ntwo\r", "\nthree\x1b[201~"]) form.handleInput(data);
  assert.equal(draft.fields[0].value, "one two three");
});

for (const newline of [enter, "\x1b[13;2u", "\x1b\r", "\n", "\x1b[106;5u"]) test("newline alias " + JSON.stringify(newline), () => {
  const draft = startDraft("New task", "/one", undefined, []);
  const form = new Form(tui, theme, draft);
  for (const key of [tab, "a", newline, "b", up, "!", down, "?"]) form.handleInput(key);
  assert.equal(form.position, 1);
  assert.equal(draft.fields[1].value, "a!\nb?");
});

for (const [name, key] of [["legacy", "\n"], ["CSI-u", "\x1b[106;5u"]]) for (const sheet of [false, true]) {
  test(name + " Ctrl+J advances from a single-line field of a " + (sheet ? "filter sheet" : "form"), () => {
    const draft = { action: "Test", fields: [{ label: "0", value: "" }, { label: "1", value: "" }], dirty: false };
    const form = sheet ? new FilterForm(theme, draft) : new Form(tui, theme, draft);
    form.handleInput(key);
    assert.equal(form.position, 1);
  });
}
