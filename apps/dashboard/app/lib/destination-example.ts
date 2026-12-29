import {
  getGuildContext, getWebhookAliasesForScope, operationsGuildId,
  type DashboardContext, type PlaceholderObject,
} from "./dashboard-data";

function concrete(value: unknown): value is string {
  return typeof value === "string" && value !== "" && value !== "*" &&
    value.trim() === value && !/[\p{Cc}]/u.test(value);
}

function validScope(value: unknown): boolean {
  // Only an explicitly empty list leaves this dimension unrestricted.
  return Array.isArray(value) && Array.from(value).every(concrete);
}

// The synthetic rows inherit ownership from their collection. Reject unexpected
// fields, ambiguous identities and unusable labels before hiding disabled rows.
function identities(rows: PlaceholderObject[], fields: string[]) {
  if (!Array.isArray(rows)) return undefined;
  const ids = new Set<string>();
  const names = new Set<string>();
  for (const row of rows) {
    if (
      !row || typeof row !== "object" || Array.isArray(row) ||
      Object.keys(row).length !== fields.length ||
      !fields.every((key) => Object.prototype.hasOwnProperty.call(row, key)) ||
      !concrete(row.id) || ids.has(row.id) || !concrete(row.name) || names.has(row.name)
    ) return undefined;
    ids.add(row.id);
    names.add(row.name);
  }
  return ids;
}

export function exampleObjectNames(items: PlaceholderObject[]) {
  const ids = identities(items, ["id", "name"]);
  if (!ids?.size || items.some(item => ids.has(item.name))) return undefined;
  return items.map(item => item.name);
}

// Server-side display data for local examples only. No configured route,
// permission, entitlement, intent or delivery readiness is inferred here.
export function destinationExample(context: DashboardContext, moduleId: "events" | "translations-and-language-mesh") {
  if (!context || (moduleId !== "events" && moduleId !== "translations-and-language-mesh")) return undefined;
  const source = getGuildContext(operationsGuildId);
  const { guild, setup, objects, modules, moduleHealth } = context;
  if (
    !source || guild !== source.guild || guild.id !== operationsGuildId ||
    setup !== source.setup || setup?.placeholder !== true || setup.guildId !== operationsGuildId ||
    objects !== source.objects || objects?.guildId !== operationsGuildId ||
    modules !== source.modules || !Array.isArray(modules) || moduleHealth !== source.moduleHealth
  ) return undefined;

  const cards = modules.filter((card) => card?.moduleId === moduleId);
  const health = moduleHealth[moduleId];
  const expected = moduleId === "events" ? "ready" : "needs_setup";
  if (
    cards.length !== 1 || cards[0].launchStatus !== "Launch" ||
    cards[0].status?.state !== expected || cards[0].status.healthState !== expected ||
    (moduleId === "events" && cards[0].status.hasWarnings !== false) ||
    health?.moduleId !== moduleId || health.state !== expected
  ) return undefined;

  const { channels, webhookAliases } = objects;
  const channelIds = identities(channels, ["id", "name"]);
  const aliasIds = identities(webhookAliases, [
    "id", "name", "targetChannelId", "moduleScope", "channelScope", "enabled",
  ]);
  if (!channelIds?.size || !aliasIds) return undefined;
  if ([...channels, ...webhookAliases].some(({ name }) => channelIds.has(name) || aliasIds.has(name))) {
    return undefined;
  }
  for (const alias of webhookAliases) {
    if (
      typeof alias.enabled !== "boolean" || !channelIds.has(alias.targetChannelId) ||
      !validScope(alias.moduleScope) || !validScope(alias.channelScope)
    ) return undefined;
  }

  // Discovery can omit the channel. Once selected, even a globally scoped
  // alias must point to that exact channel and pass both scope checks.
  const discovered = getWebhookAliasesForScope(webhookAliases, { moduleId });
  return {
    channels: channels.map(({ id, name }) => ({
      name,
      aliases: getWebhookAliasesForScope(discovered, { moduleId, channelId: id })
        .filter((alias) => alias.targetChannelId === id)
        .map((alias) => alias.name),
    })),
    aliases: discovered.map((alias) => alias.name),
  };
}
