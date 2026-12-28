import { Refusal, type Clients } from "ori-api";
import { draftKey, type Submission, type WorkbenchSession } from "./session.js";
import { describe } from "./ledger.js";
import { revisionLabel } from "./vocabulary.js";

export const DELIVERY_UNCERTAIN = "Delivery uncertain · check before retrying";

export function createSubmit(session: WorkbenchSession, host: {
  client(signal: AbortSignal): Clients;
  readonly disposed: boolean;
  writable(): boolean;
  redraw(): void;
  saveDraft(): void;
  message(text: string): void;
  clearEditor(): void;
  conflict(): void;
  saved(project: string | undefined): void;
  finish(): void;
}) {
  const { writable, redraw, saveDraft } = host;
  let write: AbortController | undefined;

  async function submit(request: Submission) {
    if (!writable()) return;
    if (session.uncertain && session.uncertain !== request) {
      host.message("Check the previous submission first");
      return;
    }
    const controller = new AbortController();
    write = controller;
    if (!request.local) session.uncertain = request;
    host.message("Saving…");
    redraw();
    try {
      const response = await request.send(host.client(controller.signal));
      if (host.disposed) return;
      session.uncertain = undefined;
      if (request.draft) session.drafts.delete(draftKey(request.draft));
      host.clearEditor();
      host.message("Saved " + response.id + (response.revision === undefined ? "" : " · " + revisionLabel(response.revision)));
      host.saved(response.opens);
    } catch (error) {
      if (host.disposed) return;
      if (request.local) {
        host.message(describe(error));
      } else if (error instanceof Refusal) {
        session.uncertain = undefined;
        host.message(describe(error));
        if (error.failure.code === "conflict") host.conflict();
      } else {
        saveDraft();
        host.message(DELIVERY_UNCERTAIN);
        host.clearEditor();
      }
    } finally {
      write = undefined;
      host.finish();
    }
  }

  return { submit, get write() { return write; } };
}
