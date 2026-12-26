import { CURSOR_MARKER, Editor, Input, Key, matchesKey, truncateToWidth, visibleWidth, type TUI } from "@earendil-works/pi-tui";
import type { Theme } from "@earendil-works/pi-coding-agent";
import { activeFields, chosenLabels, chosenValues, choiceLabel, VALUE_SEPARATOR, type Draft, type Field, type FieldSet } from "./edit.js";
import { windowStart } from "./render.js";
import { cycle, oneLine } from "./vocabulary.js";

function commit(draft: FieldSet, field: Field, value: string) {
  field.value = value;
  field.derive?.(value, draft.fields);
  draft.dirty = true;
}

function stepChoice(draft: FieldSet, field: Field, step: number) {
  const choices = field.choices!;
  const index = choices.findIndex(choice => choice.value === field.value);
  commit(draft, field, choices[cycle(index, step, choices.length)].value);
}

export class Form {
  private readonly editors: Editor[];
  private position = 0;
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
      editor.onChange = () => commit(draft, field, editor.getExpandedText());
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
      this.position = cycle(this.position, matchesKey(data, Key.tab) ? 1 : -1, activeFields(this.draft).length);
      return;
    }
    if (this.field.choices) {
      const step = matchesKey(data, Key.right) || matchesKey(data, Key.down) ? 1
        : matchesKey(data, Key.left) || matchesKey(data, Key.up) ? -1 : 0;
      if (step) stepChoice(this.draft, this.field, step);
    } else if (matchesKey(data, Key.enter)) {
      this.editor.insertTextAtCursor("\n");
    } else {
      this.editor.handleInput(data);
    }
  }

  render(width: number, height: number) {
    const fields = activeFields(this.draft);
    const label = this.draft.action + "  ·  " + (this.position + 1) + "/" + fields.length + "  " + this.field.label;
    const body = this.field.choices ? ["←  " + choiceLabel(this.field) + "  →"] : this.editor.render(width);
    if (body.length < height) return [label, ...body];
    const count = height - 1;
    const cursor = body.findIndex(line => line.includes(CURSOR_MARKER));
    const first = windowStart(cursor, body.length, count);
    return [this.field.label, ...body.slice(first, first + count)];
  }
}

export class FilterForm {
  private position = 0;
  private readonly editors: (Input | undefined)[];

  constructor(private readonly theme: Theme, readonly draft: FieldSet) {
    this.editors = draft.fields.map(field => field.choices ? undefined : new Input({ prompt: "" }));
    this.syncEditors();
  }

  syncEditors() {
    this.editors.forEach((editor, i) => editor?.setValue(this.draft.fields[i].value));
  }

  private get field() {
    return this.draft.fields[this.position];
  }

  focus(index: number) {
    this.position = index;
  }

  activateField(index: number) {
    if (index !== this.position) return this.focus(index);
    if (this.field.multiple) this.handleInput(" ");
    else if (this.field.choices) stepChoice(this.draft, this.field, 1);
  }

  handleInput(data: string) {
    const move = matchesKey(data, Key.tab) || matchesKey(data, Key.down) ? 1
      : matchesKey(data, Key.shift("tab")) || matchesKey(data, Key.up) ? -1 : 0;
    if (move) return this.focus(cycle(this.position, move, this.draft.fields.length));
    const field = this.field;
    const { choices } = field;
    if (!choices) {
      const editor = this.editors[this.position]!;
      editor.handleInput(data);
      if (editor.getValue() !== field.value) commit(this.draft, field, editor.getValue());
      return;
    }
    const step = matchesKey(data, Key.right) ? 1 : matchesKey(data, Key.left) ? -1 : 0;
    if (!field.multiple) {
      if (step || (data === " " && choices.length === 2)) stepChoice(this.draft, field, step || 1);
      return;
    }
    const cursor = field.cursor ?? 0;
    if (step) field.cursor = cycle(cursor, step, choices.length);
    else if (data === " ") {
      const chosen = new Set(chosenValues(field));
      const target = choices[cursor].value;
      if (!chosen.delete(target)) chosen.add(target);
      commit(this.draft, field, choices.filter(choice => chosen.has(choice.value)).map(choice => choice.value).join(VALUE_SEPARATOR));
    } else if (matchesKey(data, Key.delete) || data === "x") commit(this.draft, field, "");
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
      editor.focused = true;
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
      const text = (focused ? "▌ " : "  ") + this.fieldLine(fields[i], width - 2, focused);
      const line = truncateToWidth(text, width, "…", true);
      fieldHits.push({ y: lines.length, index: i });
      lines.push(focused ? this.theme.bg("selectedBg", line) : line);
    }
    if (this.field.multiple && lines.length < height) lines.push(truncateToWidth("Chosen: " + chosenLabels(this.field), width, "…"));
    if (this.field.note && lines.length < height) lines.push(truncateToWidth(this.field.note(fields), width, "…"));
    return { lines, fieldHits };
  }
}
