import { CURSOR_MARKER, Editor, Key, matchesKey, type TUI } from "@earendil-works/pi-tui";
import type { Theme } from "@earendil-works/pi-coding-agent";
import { activeFields, chosenLabels, chosenValues, choiceLabel, VALUE_SEPARATOR, type Draft, type Field, type FieldSet } from "./edit.js";

function multipleLine(field: Field, fields: readonly Field[]): string[] {
  const focused = field.choices![field.cursor ?? 0];
  const chosen = chosenValues(field);
  const count = chosen.length ? " (" + chosen.length + ")" : "";
  return ["←  " + field.label + ": " + focused.label + (chosen.includes(focused.value) ? " ✓" : "") + count + "  →", "Chosen: " + chosenLabels(field),
    ...(field.note ? [field.note([...fields])] : [])];
}

export class Form<T extends FieldSet = Draft> {
  private readonly editors: Editor[];
  private position = 0;
  stale = false;

  constructor(tui: TUI, theme: Theme, readonly draft: T) {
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
        field.derive?.(field.value, draft.fields);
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
    if (matchesKey(data, Key.tab) || matchesKey(data, Key.shift("tab"))) {
      const count = activeFields(this.draft).length;
      this.position = (this.position + (matchesKey(data, Key.tab) ? 1 : -1) + count) % count;
      return;
    }
    const { choices, value } = this.field;
    if (choices && this.field.multiple) {
      const field = this.field;
      const step = matchesKey(data, Key.right) || matchesKey(data, Key.down) ? 1
        : matchesKey(data, Key.left) || matchesKey(data, Key.up) ? -1 : 0;
      const cursor = field.cursor ?? 0;
      if (step) field.cursor = (cursor + step + choices.length) % choices.length;
      else if (data === " ") {
        const chosen = new Set(chosenValues(field));
        const target = choices[cursor].value;
        if (!chosen.delete(target)) chosen.add(target);
        field.value = choices.filter(choice => chosen.has(choice.value)).map(choice => choice.value).join(VALUE_SEPARATOR);
        field.derive?.(field.value, this.draft.fields);
        this.draft.dirty = true;
      } else if (matchesKey(data, Key.delete) || data === "x") {
        field.value = "";
        field.derive?.(field.value, this.draft.fields);
        this.draft.dirty = true;
      }
    } else if (choices) {
      const step = matchesKey(data, Key.right) || matchesKey(data, Key.down) ? 1
        : matchesKey(data, Key.left) || matchesKey(data, Key.up) ? -1 : 0;
      if (step) {
        const values = choices.map(choice => choice.value);
        this.field.value = values[(values.indexOf(value) + step + values.length) % values.length];
        this.field.derive?.(this.field.value, this.draft.fields);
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
    const body = this.field.multiple ? multipleLine(this.field, this.draft.fields)
      : this.field.choices ? ["←  " + choiceLabel(this.field) + "  →"] : this.editor.render(width);
    if (body.length < height) return [label, ...body];
    const count = height - 1;
    const cursor = body.findIndex(line => line.includes(CURSOR_MARKER));
    const first = Math.max(0, Math.min(cursor - Math.floor(count / 2), body.length - count));
    return [this.field.label, ...body.slice(first, first + count)];
  }
}
