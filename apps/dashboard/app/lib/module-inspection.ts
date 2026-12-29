import { getGuildContext, operationsGuildId, type DashboardContext } from "./dashboard-data";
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
  const status = context.modules.find(item => item.moduleId === moduleId)?.status;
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
