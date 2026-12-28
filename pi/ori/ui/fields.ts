export interface Choice {
  value: string;
  label: string;
}

export type EditKey = "title" | "desc" | "next" | "assignee" | "tags" | "acceptance" | "severity" | "evidence" | "blocking"
  | "prUrl" | "position" | "workingRevision";

export interface Field {
  multiline?: boolean;
  edited?: boolean;
  label: string;
  value: string;
  key?: EditKey;
  choices?: readonly Choice[];
  // A multiple field holds the chosen values joined by VALUE_SEPARATOR; cursor marks the choice Space toggles.
  multiple?: boolean;
  cursor?: number;
  // Called with the new text of a text field, so it can update other fields.
  derive?: (text: string, fields: Field[]) => void;
  // A line shown under a choice field, computed from the current values.
  note?: (fields: Field[]) => string;
}

export function choices(values: Iterable<string>, label: (value: string) => string): Choice[] {
  return [...values].map(value => ({ value, label: label(value) }));
}

export const VALUE_SEPARATOR = ",";

export function chosenValues(field: Field): string[] {
  return field.value ? field.value.split(VALUE_SEPARATOR) : [];
}

export function chosenLabels(field: Field): string {
  const chosen = chosenValues(field);
  return chosen.length ? field.choices!.filter(choice => chosen.includes(choice.value)).map(choice => choice.label).join(", ") : "Any";
}

export function choiceLabel(field: Field): string {
  return field.choices?.find(choice => choice.value === field.value)?.label ?? field.value;
}

export interface FieldSet {
  action: string;
  fields: Field[];
  dirty: boolean;
}

export const TOP_LEVEL = "(top level)";

export function activeFields(draft: FieldSet) {
  return draft.action === "Change status" && draft.fields[0].value !== "closed"
    ? draft.fields.slice(0, 2) : draft.fields;
}
