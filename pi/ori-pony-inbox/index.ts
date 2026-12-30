import { getAgentDir, type ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Daemon } from "ori-api";
import { loadInbox } from "./inbox.js";
import { notify, watch } from "./session.js";
import { Sync } from "./sync.js";

const GUIDANCE =
  "For a user decision on an Ori task, use mcp__ori__task_add with type=decision and parent set to the task ID " +
  "when available. Check deferred tools first. Otherwise use inbox ask for user decisions. " +
  "Use inbox request for actions only the user can perform. Reuse existing questions. Never ask through both.";

export default function oriPonyInbox(pi: ExtensionAPI) {
  const { PI_SUBAGENTS_WORKER, PI_SUBAGENTS_AGENT_ID, PI_SESSION_ID, ORI_PORT } = process.env;
  if (PI_SUBAGENTS_WORKER !== undefined || PI_SUBAGENTS_AGENT_ID !== undefined || PI_SESSION_ID !== undefined) return;
  const agentDir = getAgentDir();
  let stop: ReturnType<typeof watch> | undefined;
  let revision = 0;
  pi.on("session_start", async (_event, ctx) => {
    const start = ++revision;
    await stop?.();
    if (start !== revision) return;
    stop = undefined;
    if (ctx.mode !== "tui" || !ctx.hasUI) return;
    try {
      const inbox = loadInbox(pi, ctx);
      if (start === revision) stop = watch(ctx, new Daemon(ORI_PORT, fetch), inbox, agentDir, Sync, pi.events);
    } catch (error) {
      if (start === revision) notify(ctx, String(error));
    }
  });
  pi.on("before_agent_start", ({ systemPromptOptions: prompt }) => {
    if (!stop || !pi.getActiveTools().includes("inbox")) return;
    if (prompt.forceSystemPrompt !== undefined) prompt.forceSystemPrompt += "\n" + GUIDANCE;
    else prompt.sections["ori-pony-inbox"] = GUIDANCE;
  });
  pi.on("session_shutdown", async () => {
    revision++;
    await stop?.();
    stop = undefined;
  });
}
