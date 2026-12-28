import { getGuildContext, operationsGuildId, type DashboardContext } from "./dashboard-data";

const exampleId = "moderation-and-auto-mod";

// Only the disabled card in the original synthetic workspace gets a walkthrough.
// This controls an illustration. It never inspects a member or grants access.
export function showModerationExample(context: DashboardContext, moduleId: string): boolean {
  if (!context || moduleId !== exampleId) return false;
  const source = getGuildContext(operationsGuildId);
  const { guild, objects, setup, modules } = context;
  if (
    !source || guild !== source.guild || guild.id !== operationsGuildId ||
    objects !== source.objects || objects?.guildId !== operationsGuildId ||
    setup !== source.setup || setup?.placeholder !== true || setup.guildId !== operationsGuildId ||
    modules !== source.modules || !Array.isArray(modules)
  ) return false;

  const cards = modules.filter((card) => card?.moduleId === exampleId);
  return cards.length === 1 && cards[0].launchStatus === "Launch" &&
    cards[0].status?.state === "disabled" && cards[0].status.healthState === "needs_setup";
}
