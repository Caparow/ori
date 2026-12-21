import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Changes, Daemon, suggestedProject } from "ori-api";
import { createWorkbench, createWorkbenchSession } from "./ui/index.js";
import { Wake } from "./wake.js";
import { CREATE } from "./watches.js";

type Workbench = ReturnType<typeof createWorkbench>;

class Session {
  readonly calls = new Map<string, string>();
  readonly wake?: Wake;
  readonly changes: Changes;
  private readonly drafts = createWorkbenchSession();
  private readonly lifetime = new AbortController();
  private pane?: Workbench;
  private close?: () => void;
  private offline?: string;

  constructor(
    pi: ExtensionAPI,
    readonly ctx: ExtensionContext,
    private readonly daemon: Daemon,
  ) {
    try {
      this.wake = new Wake(pi, ctx, signal => daemon.client(signal), this.lifetime.signal);
    } catch (error) {
      ctx.ui.notify("Ori wakes unavailable: " + String(error), "error");
    }
    this.changes = new Changes(daemon, {
      invalidate: () => this.wake?.invalidate(),
      online: (online, error) => {
        this.pane?.setOnline(online);
        if (online) this.wake?.changed();
        else if (this.offline !== error) ctx.ui.notify("Ori offline: " + error, "warning");
        this.offline = error;
      },
      changed: () => {
        this.pane?.refresh();
        this.wake?.changed();
      },
    });
    this.sync();
  }

  sync() {
    this.changes.setActive(!this.lifetime.signal.aborted && (!!this.pane || !!this.wake?.active));
  }

  dispose() {
    this.lifetime.abort();
    this.close?.();
    this.changes.setActive(false);
  }

  async open() {
    this.close?.();
    const ctx = this.ctx;
    await ctx.ui.custom<void>(
      (tui, theme, keybindings, done) => {
        const lifetime = new AbortController();
        const close = () => {
          if (lifetime.signal.aborted) return;
          lifetime.abort();
          this.pane = undefined;
          this.close = undefined;
          this.sync();
          done();
        };
        this.close = close;
        const pane = createWorkbench({
          tui,
          theme,
          keybindings,
          cwd: ctx.cwd,
          session: this.drafts,
          done: close,
          online: this.changes.online,
          client: signal => this.daemon.client(AbortSignal.any([signal, lifetime.signal])),
          suggestedProject: projects => suggestedProject(ctx.cwd, projects),
        });
        this.pane = pane;
        this.sync();
        return pane;
      },
      { overlay: true, overlayOptions: { width: "96%", maxHeight: "100%" } },
    );
  }
}

export default function ori(pi: ExtensionAPI) {
  let session: Session | undefined;
  const mcp = () => pi.getAllTools().some(tool => tool.name === CREATE);
  pi.on("session_start", (_event, ctx) => {
    session?.dispose();
    session = undefined;
    if (ctx.mode === "tui") session = new Session(pi, ctx, new Daemon(process.env.ORI_PORT, fetch));
  });
  pi.on("session_shutdown", () => {
    session?.dispose();
    session = undefined;
  });
  pi.on("session_tree", () => session?.wake?.changed());
  pi.on("before_agent_start", (event, ctx) => {
    if (!session?.wake) return;
    const id = ctx.sessionManager.getSessionId();
    const guidance =
      "If " +
      CREATE +
      " is available, identify yourself as an agent for Ori decision requests and set author.session to " +
      JSON.stringify(id) +
      " so this session can receive owner answer notices.";
    const prompt = event.systemPromptOptions;
    if (prompt.forceSystemPrompt !== undefined) prompt.forceSystemPrompt += "\n" + guidance;
    else prompt.sections.ori = guidance;
  });
  pi.on("tool_call", event => {
    if (session?.wake && event.toolName === CREATE && event.input.type === "decision") {
      session.calls.set(event.toolCallId, JSON.stringify(event.input));
    }
  });
  pi.on("tool_result", async event => {
    const current = session;
    if (!current?.wake || event.toolName !== CREATE) return;
    const input = current.calls.get(event.toolCallId);
    current.calls.delete(event.toolCallId);
    if (event.isError || input === undefined) return;
    try {
      if (input !== JSON.stringify(event.input)) throw new Error("Ori decision call changed. No watch added.");
      await current.wake.observe(event);
      if (session !== current) return;
      current.sync();
      if (current.changes.online) current.wake.changed();
    } catch (error) {
      if (session === current) current.ctx.ui.notify("Ori watch failed: " + String(error), "warning");
    }
  });
  pi.on("session_compact", event => {
    if (event.reason === "manual") session?.wake?.compacted();
  });
  pi.on("session_compact_failed", event => {
    if (event.reason === "manual") session?.wake?.interrupted();
  });
  pi.on("agent_start", () => session?.wake?.started());
  pi.on("turn_end", event => session?.wake?.boundary(event));
  pi.on("agent_before_settle", event => session?.wake?.boundary(event));
  pi.on("agent_settled", event => session?.wake?.settled(event.aborted));

  pi.registerCommand("ori", {
    description: "Ori tasks and decisions. /ori wake on|off|retry controls answer notices.",
    async handler(args, ctx) {
      const current = session;
      if (!current) return ctx.ui.notify("Ori needs an interactive Pi terminal.", "warning");
      const action = args.trim();
      if (!action) {
        if (!mcp()) ctx.ui.notify("New answer watches require a decision created here using Ori MCP.", "info");
        await current.open();
        return;
      }
      if (!current.wake) return ctx.ui.notify("Ori wakes unavailable. Check the session journal.", "error");
      if (action === "wake on" || action === "wake off") {
        current.wake.toggle(action === "wake on");
        current.sync();
        if (current.changes.online) current.wake.changed();
        ctx.ui.notify("Ori " + action, "info");
      } else if (action === "wake retry") {
        if (!ctx.isIdle()) return ctx.ui.notify("Wait until Pi is idle to retry.", "warning");
        if (!current.wake.enabled) return ctx.ui.notify("Enable Ori wakes first.", "warning");
        const uncertain = current.wake.uncertain;
        if (!uncertain.length) return ctx.ui.notify("No uncertain Ori wake attempts.", "info");
        if (
          (await ctx.ui.confirm("Retry uncertain Ori notices?", "This may duplicate a previous delivery.")) &&
          session === current &&
          ctx.isIdle()
        )
          current.wake.retryUncertain(uncertain);
      } else ctx.ui.notify("Use /ori or /ori wake on|off|retry.", "info");
    },
  });
}
