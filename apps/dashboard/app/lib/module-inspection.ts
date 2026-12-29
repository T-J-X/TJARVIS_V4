import { getGuildContext, modulesSeed, operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleObjectNames } from "./destination-example";
import snapshot from "./module-access.sample.json";

// Read-only diagnostics from the synthetic worker test. Never infer a grant
// from a class, a guild's founder label or a feature being switched on.
// No caller-supplied grant, credential or customer identity is accepted.
function moduleAccessExample(context: DashboardContext, moduleId: string) {
  const source = getGuildContext(operationsGuildId);
  if (!source || !context || typeof moduleId !== "string") return undefined;
  const { guild, setup, objects, modules, moduleHealth, moduleFeatures } = context;
  if (
    guild !== source.guild || guild.id !== operationsGuildId ||
    setup !== source.setup || setup?.placeholder !== true || setup.guildId !== guild.id ||
    objects !== source.objects || objects?.guildId !== guild.id ||
    modules !== source.modules || moduleHealth !== source.moduleHealth ||
    moduleFeatures !== source.moduleFeatures || !Array.isArray(modules) ||
    snapshot.guild_id !== guild.id || !Array.isArray(snapshot.compiled_modules)
  ) return undefined;

  const cards = modules.filter(card => card?.moduleId === moduleId);
  const matches = snapshot.compiled_modules.filter(row => row?.module_id === moduleId);
  if (cards.length !== 1 || cards[0].launchStatus !== "Launch" || matches.length !== 1) return undefined;
  const { status } = cards[0];
  const row = matches[0];
  if (
    Object.keys(row).length !== 3 ||
    !["module_id", "enabled", "locked_by_entitlement"].every(key => Object.hasOwn(row, key)) ||
    typeof row.enabled !== "boolean" ||
    typeof row.locked_by_entitlement !== "boolean" || row.enabled !== status?.enabled ||
    (row.enabled && row.locked_by_entitlement)
  ) return undefined;
  return row.locked_by_entitlement ? "Locked" : "Included";
}

// Scope the read-only form independently of the catalogue badge. The health
// record and role labels never leave the example's own server and module.
export function inspectModuleExample(context: DashboardContext, moduleId: string) {
  const access = moduleAccessExample(context, moduleId);
  if (access !== "Included" || !context.objects) return { access, configuration: undefined };
  const health = context.moduleHealth[moduleId];
  const status = context.modules.find(item => item?.moduleId === moduleId)?.status;
  if (!status || health?.moduleId !== moduleId || health.state !== status.healthState) {
    return { access, configuration: undefined };
  }
  return {
    access,
    configuration: {
      health,
      features: context.moduleFeatures[moduleId] ?? [],
      roleNames: exampleObjectNames(context.objects.roles),
    },
  };
}

// The Access page indexes the same examples as the inspector. Missing
// decisions are unknown, even for Free modules. Keep the rows server-side.
export function serverAccessExample(context: DashboardContext) {
  const source = getGuildContext(context?.guild?.id);
  if (!source || source.guild !== context.guild || source.setup !== context.setup ||
      source.modules !== context.modules || !Array.isArray(context.modules)) return undefined;

  const expected = new Map(modulesSeed.map(item => [item.moduleId, item.launchStatus]));
  for (const card of context.modules) {
    if (!card || expected.get(card.moduleId) !== card.launchStatus || !expected.delete(card.moduleId)) {
      return undefined;
    }
  }
  if (expected.size) return undefined;

  const launch = context.modules.filter(card => card.launchStatus === "Launch");
  const rows = launch.flatMap(card => {
    const access = moduleAccessExample(context, card.moduleId);
    if (!access || !card.status) return [];
    const { moduleId, name, category, pricingClass, launchStatus } = card;
    return [{ moduleId, name, category, pricingClass, launchStatus, enabled: card.status.enabled, access }];
  });
  const setup = context.setup;
  const permissions = setup?.placeholder === true && setup.guildId === context.guild.id
    ? setup.permissionSnapshot : undefined;
  return {
    rows,
    included: rows.filter(row => row.access === "Included").length,
    locked: rows.filter(row => row.access === "Locked").length,
    unavailable: launch.length - rows.length,
    permissions,
  };
}
