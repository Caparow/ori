import { CURSOR_MARKER, Editor, Key, matchesKey, type TUI } from "@earendil-works/pi-tui";
import type { Theme } from "@earendil-works/pi-coding-agent";
import { activeFields, type Draft } from "./edit.js";

export class Form {
  private readonly editors: Editor[];
  private position = 0;
  escaping = false;
  stale = false;

  constructor(tui: TUI, theme: Theme, readonly draft: Draft) {
    const accent = (text: string) => theme.fg("accent", text);
    const dim = (text: string) => theme.fg("dim", text);
    this.editors = draft.fields.map(field => {
      const editor = new Editor(tui, {
        borderColor: accent,
        selectList: { selectedPrefix: accent, selectedText: accent, description: dim, scrollInfo: dim, noMatch: dim },
      });
      editor.disableSubmit = true;
      editor.focused = true;
      editor.setText(field.value);
      editor.onChange = () => {
        field.value = editor.getExpandedText();
        draft.dirty = true;
      };
      return editor;
    });
  }

  private get editor() {
    return this.editors[this.position];
  }

  private get field() {
    return this.draft.fields[this.position];
  }

  get multiple() {
    return activeFields(this.draft).length > 1;
  }

  handleInput(data: string) {
    this.escaping = false;
    if (matchesKey(data, Key.tab) || matchesKey(data, Key.shift("tab"))) {
      const count = activeFields(this.draft).length;
      this.position = (this.position + (matchesKey(data, Key.tab) ? 1 : -1) + count) % count;
      return;
    }
    const { choices, value } = this.field;
    if (choices) {
      const step = matchesKey(data, Key.right) || matchesKey(data, Key.down) ? 1
        : matchesKey(data, Key.left) || matchesKey(data, Key.up) ? -1 : 0;
      if (step) {
        this.field.value = choices[(choices.indexOf(value) + step + choices.length) % choices.length];
        this.draft.dirty = true;
      }
    } else if (matchesKey(data, Key.enter)) {
      this.editor.insertTextAtCursor("\n");
    } else {
      this.editor.handleInput(data);
    }
  }

  render(width: number, height: number) {
    const fields = activeFields(this.draft);
    const label = this.draft.action + "  ·  " + (this.position + 1) + "/" + fields.length + "  " + this.field.label;
    const body = this.field.choices ? ["←  " + this.field.value + "  →"] : this.editor.render(width);
    if (body.length < height) return [label, ...body];
    const count = height - 1;
    const cursor = body.findIndex(line => line.includes(CURSOR_MARKER));
    const first = Math.max(0, Math.min(cursor - Math.floor(count / 2), body.length - count));
    return [this.field.label, ...body.slice(first, first + count)];
  }
}
