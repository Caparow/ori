import { CURSOR_MARKER, Editor, Input, truncateToWidth, visibleWidth, type TUI } from "@earendil-works/pi-tui";
import type { Theme } from "@earendil-works/pi-coding-agent";
import { activeFields, chosenLabels, chosenValues, choiceLabel, VALUE_SEPARATOR, type Field, type FieldSet } from "./fields.js";
import { type Draft, type FilterDraft } from "./session.js";
import { bound, inputFor } from "./keys.js";
import { selectedLine } from "./paint.js";
import { ROW_MARGIN, windowStart } from "./fit.js";
import { cycle, oneLine } from "./vocabulary.js";

function commit(draft: FieldSet, field: Field, value: string) {
  field.value = value;
  field.edited = true;
  field.derive?.(value, draft.fields);
  draft.dirty = true;
}

function stepChoice(draft: FieldSet, field: Field, step: number) {
  const choices = field.choices!;
  const index = choices.findIndex(choice => choice.value === field.value);
  commit(draft, field, choices[cycle(index, step, choices.length)].value);
}

export function inputCursor(input: Input, restore?: number) {
  if (restore !== undefined) input["cursor"] = Math.max(0, Math.min(restore, input.getValue().length));
  return input["cursor"];
}

export class SingleLineInput extends Input {
  private paste = "";

  get pasting() {
    return this.paste.length > 0;
  }

  override handleInput(data: string) {
    if (this.pasting || data.startsWith("\x1b[200~")) {
      this.paste += data;
      if (!this.paste.includes("\x1b[201~")) return;
      data = this.paste.replace(/\r\n?|\n/g, " ");
      this.paste = "";
    }
    super.handleInput(data);
  }
}

function fieldStep(data: string, position: number, count: number, multiline: boolean) {
  if (bound(data, "tab") || (!multiline && bound(data, "down"))) return cycle(position, 1, count);
  if (bound(data, "prevTab") || (!multiline && bound(data, "up"))) return cycle(position, -1, count);
  if (!multiline && (bound(data, "enter") || bound(data, "newlineCtrl"))) return Math.min(position + 1, count - 1);
}

export class Form {
  private readonly editors: (Editor | SingleLineInput | undefined)[];
  private position = 0;
  stale = false;

  constructor(tui: TUI, theme: Theme, readonly draft: Draft) {
    const accent = (text: string) => theme.fg("accent", text);
    const dim = (text: string) => theme.fg("dim", text);
    this.editors = draft.fields.map(field => {
      if (field.choices) return;
      if (!field.multiline && !/[\r\n]/.test(field.value)) {
        const input = new SingleLineInput({ prompt: "" });
        input.focused = true;
        input.setValue(field.value.replaceAll("\t", "    "));
        return input;
      }
      const editor = new Editor(tui, {
        borderColor: accent,
        selectList: { selectedPrefix: accent, selectedText: accent, description: dim, scrollInfo: dim, noMatch: dim },
      });
      editor.disableSubmit = true;
      editor.focused = true;
      editor.setText(field.value);
      editor.onChange = () => commit(draft, field, editor.getExpandedText());
      return editor;
    });
  }

  private get editor() {
    return this.editors[this.position];
  }

  get field() {
    return this.draft.fields[this.position];
  }

  get multiple() {
    return activeFields(this.draft).length > 1;
  }

  get pasting() {
    return this.editor instanceof SingleLineInput && this.editor.pasting;
  }

  get multiline() {
    return this.editor instanceof Editor;
  }

  handleInput(data: string) {
    const next = this.pasting ? undefined : fieldStep(data, this.position, activeFields(this.draft).length, this.multiline);
    if (next !== undefined) {
      this.position = next;
      return;
    }
    const editor = this.editor;
    if (!editor) {
      const step = bound(data, "right") ? 1 : bound(data, "left") ? -1 : 0;
      if (step) stepChoice(this.draft, this.field, step);
    } else if (editor instanceof Input) {
      const before = editor.getValue();
      editor.handleInput(data);
      if (editor.getValue() !== before) commit(this.draft, this.field, editor.getValue());
    } else if (bound(data, "enter") || bound(data, "newlineShift")
      || bound(data, "newlineAlt") || bound(data, "newlineCtrl")) {
      editor.insertTextAtCursor("\n");
    } else editor.handleInput(data);
  }

  render(width: number, height: number) {
    const fields = activeFields(this.draft);
    const label = this.draft.action + "  ·  " + (this.position + 1) + "/" + fields.length + "  " + this.field.label;
    const body = this.field.choices ? ["←  " + choiceLabel(this.field) + "  →"] : this.editor!.render(width);
    if (body.length < height) return [label, ...body];
    const count = height - 1;
    const cursor = body.findIndex(line => line.includes(CURSOR_MARKER));
    const first = windowStart(cursor, body.length, count);
    return [this.field.label, ...body.slice(first, first + count)];
  }
}

export class FilterForm {
  private position = 0;
  private readonly editors: (SingleLineInput | undefined)[];

  constructor(private readonly theme: Theme, readonly draft: FieldSet) {
    this.editors = [];
    this.syncEditors();
    this.focus(0);
  }

  snapshot(): FilterDraft {
    const values: FilterDraft["values"] = new Map();
    this.draft.fields.forEach((field, i) => {
      const editor = this.editors[i];
      values.set(field.label, { value: field.value, cursor: editor ? inputCursor(editor) : field.cursor });
    });
    return { values, position: this.position };
  }

  restore(saved: FilterDraft) {
    for (const [i, field] of this.draft.fields.entries()) {
      const held = saved.values.get(field.label);
      if (!held || (field.choices && !field.multiple && !field.choices.some(choice => choice.value === held.value))) continue;
      field.value = held.value;
      if (field.derive && !field.multiple) {
        field.derive(field.value, this.draft.fields);
        this.syncEditors();
      }
      const editor = this.editors[i];
      if (editor) {
        editor.setValue(field.value);
        inputCursor(editor, held.cursor);
      } else field.cursor = held.cursor;
    }
    this.focus(Math.min(saved.position, this.draft.fields.length - 1));
    this.draft.dirty = true;
  }

  syncEditors() {
    const { fields } = this.draft;
    this.editors.length = fields.length;
    fields.forEach((field, i) => {
      if (field.choices) return;
      const editor = this.editors[i] ??= new SingleLineInput({ prompt: "" });
      if (editor.getValue() !== field.value) editor.setValue(field.value);
    });
    if (this.position >= fields.length) this.focus(fields.length - 1);
  }

  get field() {
    return this.draft.fields[this.position];
  }

  get pasting() {
    return this.editors[this.position]?.pasting;
  }

  focus(index: number) {
    const previous = this.editors[this.position];
    if (previous) previous.focused = false;
    this.position = index;
    const editor = this.editors[index];
    if (editor) editor.focused = true;
  }

  activateField(index: number) {
    if (index !== this.position) return this.focus(index);
    if (this.field.multiple) this.handleInput(inputFor("toggle"));
    else if (this.field.choices) this.handleInput(inputFor("right"));
  }

  handleInput(data: string) {
    const next = this.pasting ? undefined : fieldStep(data, this.position, this.draft.fields.length, false);
    if (next !== undefined) return this.focus(next);
    const field = this.field;
    const { choices } = field;
    if (!choices) {
      const editor = this.editors[this.position]!;
      editor.handleInput(data);
      if (editor.getValue() !== field.value) commit(this.draft, field, editor.getValue());
      return;
    }
    const step = bound(data, "right") ? 1 : bound(data, "left") ? -1 : 0;
    if (!field.multiple) {
      if (step || (bound(data, "toggle") && choices.length === 2)) {
        stepChoice(this.draft, field, step || 1);
        if (field.derive) this.syncEditors();
      }
      return;
    }
    const cursor = field.cursor ?? 0;
    if (step) field.cursor = cycle(cursor, step, choices.length);
    else if (bound(data, "toggle")) {
      const chosen = new Set(chosenValues(field));
      const target = choices[cursor].value;
      if (!chosen.delete(target)) chosen.add(target);
      commit(this.draft, field, choices.filter(choice => chosen.has(choice.value)).map(choice => choice.value).join(VALUE_SEPARATOR));
    } else if (bound(data, "delete") || bound(data, "clearOne")) commit(this.draft, field, "");
  }

  naturalHeight(_width: number) {
    return 1 + this.draft.fields.length + (this.field.multiple ? 1 : 0) + (this.field.note ? 1 : 0);
  }

  private fieldLine(field: Field, width: number, focused: boolean) {
    if (!field.choices) {
      // The period fields keep their time zone and date format in the header only.
      const label = truncateToWidth(field.label.split(/ \(.+\) · /)[0], width - 5, "…") + ": ";
      if (!focused) return label + oneLine(field.value);
      const editor = this.editors[this.position]!;
      return label + editor.render(width - visibleWidth(label))[0];
    }
    const prefix = field.label + ": ";
    if (field.multiple) {
      if (!focused) return prefix + chosenLabels(field);
      const choice = field.choices[field.cursor ?? 0];
      const chosen = chosenValues(field);
      const mark = chosen.includes(choice.value) ? " ✓" : "";
      const room = width - visibleWidth(prefix + mark);
      const count = chosen.length ? " (" + chosen.length + ")" : "";
      const suffix = visibleWidth(count) < room ? count : "";
      return prefix + truncateToWidth(choice.label, room - visibleWidth(suffix), "…") + mark + suffix;
    }
    const value = choiceLabel(field);
    const arrows = prefix + "←  " + value + "  →";
    if (focused && visibleWidth(arrows) <= width) return arrows;
    if (value.startsWith(field.label + " ")) return value;
    return truncateToWidth(field.label, Math.max(4, width - visibleWidth(value) - 2), "…") + ": " + value;
  }

  renderPanel(width: number, height: number) {
    const { fields, action } = this.draft;
    const lines: string[] = [];
    const fieldHits: { y: number; index: number }[] = [];
    if (height <= 0) return { lines, fieldHits };
    if (height > 1) {
      const header = action + "  ·  " + (this.position + 1) + "/" + fields.length + "  " + this.field.label;
      lines.push(this.theme.bold(truncateToWidth(header, width, "…")));
    }
    const count = height - lines.length;
    const first = windowStart(this.position, fields.length, count);
    for (let i = first; i < Math.min(fields.length, first + count); i++) {
      const focused = i === this.position;
      const text = truncateToWidth(this.fieldLine(fields[i], width - ROW_MARGIN, focused), width - ROW_MARGIN, "…");
      fieldHits.push({ y: lines.length, index: i });
      lines.push(focused ? selectedLine(this.theme, text, width) : truncateToWidth("  " + text, width, "", true));
    }
    if (this.field.multiple && lines.length < height) lines.push(truncateToWidth("Chosen: " + chosenLabels(this.field), width, "…"));
    if (this.field.note && lines.length < height) lines.push(truncateToWidth(this.field.note(fields), width, "…"));
    return { lines, fieldHits };
  }
}
