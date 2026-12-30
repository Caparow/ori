import type { ExtensionAPI, ExtensionContext, Theme } from "@earendil-works/pi-coding-agent";
import { mixColors, parseColor, visibleWidth, type Component, type TUI } from "@earendil-works/pi-tui";
import { Changes, Daemon, input, ProjectService } from "ori-api";
import { UNREADABLE_TAB, workspaceAttention } from "./ui/attention.js";
import { createWorkbench, createWorkbenchSession, type Clock, type Presentation } from "./ui/index.js";
import { Wake } from "./wake.js";
import { CREATE } from "./watches.js";

type Workbench = ReturnType<typeof createWorkbench>;
const LAUNCHER = "ori";
const BORDER_ORDER = 55;
const ICON = "🧙";
const WIDE_BORDER = 120;
const SURFACE = { light: parseColor("#f7f6f6"), dark: parseColor("#21252c") };
const BORDER_TINT = 0.2;

type BorderUI = ExtensionContext["ui"] & {
  setWidget(key: string, factory: (tui: TUI, theme: Theme) => Component,
    options: { placement: "borderBottomLeft"; order: number }): void;
};

function hasOrderedBorder(ui: ExtensionContext["ui"]): ui is BorderUI {
  return "setFooterOptions" in ui && typeof ui.setFooterOptions === "function";
}

function presentationOptions(ui: ExtensionContext["ui"], mode: Presentation) {
  if (hasOrderedBorder(ui))
    return { overlay: false, retainEditorBorders: mode === "inline", fullscreen: mode === "maximized" };
  return { overlay: mode === "maximized", overlayOptions: { width: "96%", maxHeight: "100%" } as const };
}

function launcher(ui: ExtensionContext["ui"], toggle: () => void) {
  let label = ICON;
  let repaint: () => void;
  if (hasOrderedBorder(ui)) ui.setWidget(LAUNCHER, (tui, theme) => {
    repaint = () => tui.requestRender();
    function compact(width: number) {
      if (width < visibleWidth(ICON)) return "";
      return visibleWidth(label) <= width ? label : ICON;
    }
    function badge(width: number) {
      if (width < visibleWidth(label) + 2) return compact(width);
      const padded = " " + label + " ";
      if (width < WIDE_BORDER) return padded;
      const bg = mixColors(SURFACE[theme.appearance], theme.colors.border, BORDER_TINT, "srgb");
      return theme.style(padded, { fg: "text", bg });
    }
    return {
      render: width => [badge(width)],
      renderCompact: compact,
      invalidate() {},
      handleMouse(event: { type: string; button: string }) {
        if (event.type !== "click" || event.button !== "left") return;
        toggle();
        return { handled: true };
      },
    };
  }, { placement: "borderBottomLeft", order: BORDER_ORDER });
  else {
    repaint = () => ui.setStatus(LAUNCHER, label + " /ori");
    repaint();
  }
  return {
    update(count?: bigint, unavailable?: bigint) {
      const next = ICON + (count && count > 0n ? " " + count : "") + (unavailable && unavailable > 0n ? " " + UNREADABLE_TAB : "");
      if (next === label) return;
      label = next;
      repaint();
    },
    dispose() {
      if (hasOrderedBorder(ui)) ui.setWidget(LAUNCHER, undefined);
      else ui.setStatus(LAUNCHER, undefined);
    },
  };
}

const ANIMATION_OFF = "off";
const TIMER_CLOCK: Clock = {
  every(callback, ms) {
    const timer = setInterval(callback, ms);
    return () => clearInterval(timer);
  },
};

class Session {
  readonly calls = new Map<string, string>();
  readonly wake?: Wake;
  readonly changes: Changes;
  private readonly drafts = createWorkbenchSession();
  private readonly lifetime = new AbortController();
  private readonly badge: ReturnType<typeof launcher>;
  private resolving?: AbortController;
  private resolved = false;
  private reading?: AbortController;
  private attention?: ReturnType<typeof workspaceAttention>;
  private pending?: Promise<void>;
  private release?: () => void;
  private pane?: Workbench;
  private project?: string;
  private directoryError?: string;
  private close?: () => void;
  private offline?: string;

  constructor(
    private readonly pi: ExtensionAPI,
    readonly ctx: ExtensionContext,
    private readonly daemon: Daemon,
    private readonly animate: boolean,
  ) {
    try {
      this.wake = new Wake(pi, ctx, signal => daemon.client(signal), this.lifetime.signal, () => this.changes.online);
    } catch (error) {
      ctx.ui.notify("Ori wakes unavailable: " + String(error), "error");
    }
    this.changes = new Changes(daemon, {
      invalidate: () => {
        this.wake?.invalidate();
        this.resolving?.abort();
        // Invalidate immediately, but wait for the stream's coalesced change before reading again.
        if (this.reading && !this.release) this.pending = new Promise(resolve => { this.release = resolve; });
      },
      online: (online, error) => {
        if (online) {
          this.wake?.changed();
          void this.refreshAttention();
        } else {
          this.wake?.invalidate();
          this.resolving?.abort();
          this.resolved = false;
          this.cancelAttention();
          this.badge.update();
          if (error !== undefined && this.offline !== error) ctx.ui.notify("Ori offline: " + error, "warning");
        }
        this.pane?.setOnline(online);
        if (!online) this.pane?.setProjectResolved(false);
        this.offline = error;
      },
      changed: () => {
        this.wake?.changed();
        void this.refreshAttention();
      },
    });
    this.badge = launcher(ctx.ui, () => this.close ? this.close() : void this.open());
    this.changes.setActive(true);
  }

  private cancelAttention() {
    this.reading?.abort();
    this.release?.();
    this.release = undefined;
    this.pending = undefined;
    this.reading = undefined;
    this.attention = undefined;
  }

  private async refreshAttention() {
    this.resolving?.abort();
    this.resolving = new AbortController();
    const { signal } = this.resolving;
    let project: string | undefined;
    try {
      const { root, registered } = await this.daemon.client(signal).projects.projectResolveJson(
        input(ProjectService.methods.projectresolve.In, { directory: this.ctx.cwd }));
      if (signal.aborted) return;
      project = registered ? root : undefined;
      this.directoryError = undefined;
    } catch (error) {
      if (signal.aborted) return;
      const message = String(error);
      if (this.directoryError !== message)
        this.ctx.ui.notify("Ori could not resolve the working directory. Using All Projects. " + message, "warning");
      this.directoryError = message;
    }
    this.resolving = undefined;
    if (project !== this.project) this.cancelAttention();
    this.project = project;
    this.release?.();
    this.release = undefined;
    if (!this.reading) this.readAttention(error => {
      if (this.changes.online && project === this.project) this.ctx.ui.notify("Ori attention: " + String(error), "warning");
    });
    this.resolved = true;
    // A pane that was waiting reads now; any other is told of the change.
    if (!this.pane?.setProjectResolved(true)) this.pane?.refresh();
  }

  private readAttention(warn?: (error: unknown) => void) {
    if (this.attention) return this.attention;
    const controller = new AbortController();
    this.reading = controller;
    const client = this.daemon.client(controller.signal);
    const read = async () => {
      for (;;) {
        this.pending = undefined;
        const result = await workspaceAttention(client, this.project).catch(error => {
          if (!this.pending) throw error;
        });
        controller.signal.throwIfAborted();
        if (!result || this.pending) {
          await this.pending;
          controller.signal.throwIfAborted();
          continue;
        }
        this.badge.update(result.count, result.unavailable);
        return result;
      }
    };
    const finish = () => {
      if (this.reading === controller) this.cancelAttention();
    };
    const attention = read();
    void attention.then(finish, error => {
      if (!controller.signal.aborted) {
        this.badge.update();
        warn?.(error);
      }
      finish();
    });
    return this.attention = attention;
  }

  dispose() {
    this.lifetime.abort();
    this.resolving?.abort();
    this.cancelAttention();
    this.badge.dispose();
    this.close?.();
    this.changes.setActive(false);
  }

  async open() {
    if (this.lifetime.signal.aborted || this.close) return;
    const ctx = this.ctx;
    let presentation: Presentation | undefined = "inline";
    let finish: ((next?: Presentation) => void) | undefined;
    const close = () => {
      if (this.close !== close) return;
      this.pane?.dispose();
      this.pane = undefined;
      this.close = undefined;
      finish?.();
    };
    this.close = close;
    try {
      if (!this.pi.getAllTools().some(tool => tool.name === CREATE))
        ctx.ui.notify("New answer watches require a decision created here using Ori MCP.", "info");
      while (this.close === close && presentation) {
        const mode: Presentation = presentation;
        presentation = await ctx.ui.custom<Presentation | undefined>((tui, theme, _keybindings, done) => {
          if (this.close !== close) {
            done(undefined);
            return { render: () => [], invalidate() {} };
          }
          finish = done;
          this.pane ??= createWorkbench({
            tui,
            theme,
            currentProject: () => this.project,
            // A pane opened during a resolution waits for it, so that it pins the project it returns.
            projectResolved: this.resolved && !this.resolving,
            registeredProjects: () => this.changes.projects,
            workingDirectory: () => this.ctx.cwd,
            session: this.drafts,
            done: close,
            toggleSize: () => finish?.(presentation === "inline" ? "maximized" : "inline"),
            online: this.changes.online,
            animate: this.animate,
            clock: TIMER_CLOCK,
            client: signal => this.daemon.client(signal),
            workspaceAttention: () => this.readAttention(),
          });
          return this.pane.view(mode);
        }, presentationOptions(ctx.ui, mode));
      }
    } catch (error) {
      if (!this.lifetime.signal.aborted) ctx.ui.notify("Could not open Ori: " + String(error), "error");
    } finally {
      close();
    }
  }
}

export default function ori(pi: ExtensionAPI) {
  let session: Session | undefined;
  pi.on("session_start", (_event, ctx) => {
    session?.dispose();
    session = undefined;
    if (ctx.mode === "tui") session = new Session(pi, ctx, new Daemon(process.env.ORI_PORT, fetch), process.env.ORI_ANIMATION !== ANIMATION_OFF);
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
      if (!action) return current.open();
      if (!current.wake) return ctx.ui.notify("Ori wakes unavailable. Check the session journal.", "error");
      if (action === "wake on" || action === "wake off") {
        current.wake.toggle(action === "wake on");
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
