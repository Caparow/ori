import { TaskService, type Continuation } from "../contract/index.js";
import { Refusal, type Clients } from "./client.js";

type OptionalKeys<T> = { [K in keyof T]-?: undefined extends T[K] ? K : never }[keyof T];
type Fields<T> = Omit<T, OptionalKeys<T>> & Partial<Pick<T, OptionalKeys<T>>>;

// Baboon fromPlain requires an explicit undefined for each optional field.
export function input<T, R>(type: { fromPlain(fields: T): R }, fields: Fields<NoInfer<T>>): R {
  return type.fromPlain(fields as T);
}

export async function pages<T extends { nextCursor: string | undefined }>(
  request: (cursor: string | undefined) => Promise<T>,
): Promise<T[]> {
  let restarted = false;
  for (;;) {
    const result: T[] = [];
    let cursor: string | undefined;
    try {
      do {
        const page = await request(cursor);
        result.push(page);
        cursor = page.nextCursor;
      } while (cursor !== undefined);
      return result;
    } catch (error) {
      if (restarted || cursor === undefined || !(error instanceof Refusal) || error.failure.code !== "cursor_stale") throw error;
      restarted = true;
    }
  }
}

export async function remainder(client: Clients, project: string, task: string | undefined, token: string): Promise<string> {
  let text = "";
  let cursor: string | undefined = token;
  while (cursor !== undefined) {
    const page = await client.tasks.taskReadJson(input(TaskService.methods.taskread.In, { project, task, cursor }));
    text += page.text;
    cursor = page.nextCursor;
    if (page.eof !== (cursor === undefined)) throw new Error("Incomplete continuation");
  }
  return text;
}

export async function complete(client: Clients, project: string, task: string,
  parts: readonly Continuation[] | undefined, field: string, start: string | undefined): Promise<string | undefined> {
  const part = parts?.find(item => item.field === "/" + field);
  return part ? (start ?? "") + await remainder(client, project, task, part.cursor) : start;
}
