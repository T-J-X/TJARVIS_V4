import { operationsGuildId, type DashboardContext } from "./dashboard-data";
import { translationDestinations } from "./translation-destinations";
import { translationMeshExample } from "./translation-mesh-example";
import sample from "./translation-route.sample.json";

const moduleKey = "translations-and-language-mesh";
const allowed = [
  { code: "en", alias: { id: "wa-3", name: "global-fallback" } },
  { code: "fr", alias: null },
  { code: "de", alias: { id: "wa-2", name: "translations-forward" } },
] as const;

export type RouteChannel = { channel: string; language: string; code: string; alias: string | null };
export type RouteOptions = {
  channels: RouteChannel[];
  directions: { source: string; target: string; status: "listed" | "unlisted" | "recorded" }[];
};

function exact(row: object, keys: string[]) {
  return !!row && typeof row === "object" && !Array.isArray(row) &&
    Object.keys(row).length === keys.length && keys.every(key => Object.hasOwn(row, key));
}

// Reuse the checked sample channel bindings. The only recorded result is
// for the original embedded English-to-German example. A native alias is
// a separate exact destination match and carries no test evidence.
export function translationRouteExample(context: DashboardContext, moduleId: string): RouteOptions | undefined {
  const sources = translationMeshExample(context, moduleId);
  if (!sources || !context.objects || moduleId !== moduleKey ||
      !exact(sample, ["guild_id", "module_id", "directions"]) ||
      sample.guild_id !== operationsGuildId || sample.module_id !== moduleKey ||
      !Array.isArray(sample.directions) || sample.directions.length !== 6) return undefined;
  const destinations = translationDestinations(context, moduleId);
  if (!destinations) return undefined;

  const channels: RouteChannel[] = [];
  for (const { code, alias } of allowed) {
    const source = sources.find(item => item.code === code);
    if (!source) return undefined;
    const destination = destinations.channels.find(item => item.name === source.channel);
    if (!destination) return undefined;
    const exactAlias = alias && destination.aliases.length === 1 && destination.aliases[0] === alias.name &&
      context.objects.webhookAliases.some(item => item.id === alias.id && item.name === alias.name);
    channels.push({ code, channel: source.channel, language: source.language, alias: exactAlias ? alias.name : null });
  }

  const seen = new Set<string>();
  const directions: RouteOptions["directions"] = [];
  for (const row of sample.directions) {
    if (!exact(row, ["source", "target", "status"])) return undefined;
    const { source, target, status } = row;
    if (source === target || !channels.some(item => item.code === source) ||
        !channels.some(item => item.code === target)) return undefined;
    const key = source + "-" + target;
    const expected = key === "en-de" ? "recorded" : key === "de-en" ? "unlisted" : "listed";
    if (status !== expected || seen.has(key)) return undefined;
    seen.add(key);
    directions.push({ source, target, status: expected });
  }
  return { channels, directions };
}
