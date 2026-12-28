import { apiRoutes, type ApiResponse } from "./api/client";
import { responseContract } from "./api/response-guards";
import type { HealthResponse } from "./api/types";
import { getGuildContext, operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleTargets } from "./example-targets";

const draft = {
  guildId: operationsGuildId,
  moduleId: "auto-responder-and-triggers",
  channelId: "c-1",
} as const;

const checkedAt = "2026-07-05T00:00:00Z";

// A single synthetic intent check, separate from the guild's actual status.
// No Discord permission, webhook, grant or message is part of this example.
export const responderHealthSample: HealthResponse = {
  placeholder: true,
  placeholder_reason: "Synthetic Auto-Responder example",
  guild_id: draft.guildId,
  status: "placeholder",
  checks: ["MESSAGE_CONTENT"],
  checked_at: checkedAt,
  module_health: [{
    module_id: draft.moduleId,
    guild_id: draft.guildId,
    state: "intent_required",
    severity: "blocking",
    summary: "Message Content Intent is unconfirmed",
    details: "Automatic keyword and pattern rules cannot run.",
    checks: [],
    checked_at: checkedAt,
  }],
};

export function responderExample(
  context: DashboardContext | undefined,
  moduleId: string,
  health: ApiResponse<HealthResponse> | undefined,
) {
  if (!context || moduleId !== draft.moduleId || !health) return undefined;
  const source = getGuildContext(draft.guildId);
  if (
    !source || context.guild !== source.guild || context.moduleHealth !== source.moduleHealth ||
    context.moduleHealth[moduleId] !== undefined || !Array.isArray(context.objects?.channels)
  ) return undefined;
  const targets = exampleTargets(context, moduleId, draft);
  if (!targets) return undefined;

  // Use the same shape, uniqueness and guild checks as getHealth, offline.
  const contract = responseContract("GET", apiRoutes.health(context.guild.id));
  if (!contract || !("read" in contract) || !contract.read(health) || "error" in health) return undefined;
  if (
    health.status !== "placeholder" || health.checked_at !== checkedAt ||
    health.checks.length !== 1 || health.checks[0] !== "MESSAGE_CONTENT" ||
    health.module_health.length !== 1
  ) return undefined;

  const [entry] = health.module_health;
  if (
    entry.module_id !== moduleId || entry.state !== "intent_required" ||
    entry.severity !== "blocking" || entry.checked_at !== checkedAt || entry.checks.length !== 0
  ) return undefined;

  return { channelName: targets.channelName, state: entry.state } as const;
}
