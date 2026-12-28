import { getGuildContext, operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleTargets } from "./example-targets";

const sample = {
  guildId: operationsGuildId,
  moduleId: "onboarding-welcome-and-goodbye",
  channelId: "c-1",
  roleId: "r-3",
} as const;

// This example belongs only to the original disabled synthetic card.
// No member, event, template or target identifier is sent to the browser.
export function welcomeExample(context: DashboardContext, moduleId: string) {
  if (!context || moduleId !== sample.moduleId) return undefined;
  const source = getGuildContext(sample.guildId);
  const labels = (rows: unknown) => Array.isArray(rows) && rows.every(
    (row) => typeof row?.id === "string" && typeof row.name === "string",
  );
  if (
    !source || context.guild !== source.guild ||
    !Array.isArray(context.modules) || !context.modules.every((card) => card?.moduleId) ||
    !labels(context.objects?.channels) || !labels(context.objects?.roles)
  ) return undefined;

  const card = context.modules.find((item) => item.moduleId === moduleId);
  if (card?.status?.healthState !== "needs_setup") return undefined;
  const targets = exampleTargets(context, moduleId, sample);
  if (targets?.channelName !== "#general" || targets.roleName !== "Viewer") return undefined;
  return { channelName: targets.channelName, roleName: targets.roleName };
}
