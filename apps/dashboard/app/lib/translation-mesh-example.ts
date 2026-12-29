import { operationsGeneralChannelId, operationsGuildId, type DashboardContext } from "./dashboard-data";
import { inspectModuleExample } from "./module-inspection";
import { translationDestinations } from "./translation-destinations";
import sample from "./translation-mesh.sample.json";

const moduleKey = "translations-and-language-mesh";

// These four nodes belong to the synthetic example only. Language labels
// are illustrative. They say nothing about a provider's supported pairs.
const bindings = [
  { id: operationsGeneralChannelId, channel: "#general", code: "en", language: "English" },
  { id: "c-2", channel: "#announcements", code: "fr", language: "French" },
  { id: "c-3", channel: "#alerts", code: "de", language: "German" },
  { id: "removed-example", channel: null, code: "es", language: "Spanish" },
] as const;

type Label = { channel: string | null; language: string; code: string };
export type MeshDestination = Label & { state: "candidate" | "recorded" | "missing" };
export type MeshSource = Label & {
  channel: string;
  original: MeshDestination[];
  retry: MeshDestination[];
  echo: "translated";
  noIntent: "unconfirmed";
};

function exact(row: object, keys: string[]) {
  return !!row && typeof row === "object" && !Array.isArray(row) &&
    Object.keys(row).length === keys.length && keys.every(key => Object.hasOwn(row, key));
}

// Validate the saved order and the two observations independently. These are
// frozen Rust results, never an automatic routing decision in the browser.
function routes(states: string[], source: number, retry: boolean) {
  if (!Array.isArray(states) || states.length !== bindings.length) return undefined;
  const routes: MeshDestination[] = [];
  for (const [index, binding] of bindings.entries()) {
    const state = states[index];
    if (index === source) {
      if (state !== "source") return undefined;
      continue;
    }
    const expected = binding.channel === null ? "missing" :
      retry && index === (source + 1) % 3 ? "recorded" : "candidate";
    if (state !== expected) return undefined;
    routes.push({ channel: binding.channel, language: binding.language, code: binding.code, state: expected });
  }
  return routes;
}

export function translationMeshExample(context: DashboardContext, moduleId: string): MeshSource[] | undefined {
  if (moduleId !== moduleKey || !context?.objects ||
      !Array.isArray(context.modules) || !Array.from(context.modules).every(item => item?.moduleId) ||
      !inspectModuleExample(context, moduleId).configuration ||
      !translationDestinations(context, moduleId) ||
      context.modules.find(item => item.moduleId === moduleId)?.status?.enabled !== false ||
      !exact(sample, ["guild_id", "module_id", "nodes", "sources"]) ||
      sample.guild_id !== operationsGuildId || sample.module_id !== moduleKey ||
      !Array.isArray(sample.nodes) || sample.nodes.length !== bindings.length ||
      !Array.isArray(sample.sources) || sample.sources.length !== 3) return undefined;

  // The destination resolver has already rejected duplicate or unsafe
  // labels. Require the exact node-to-channel binding as well. A deleted
  // destination never borrows the next available channel's identity.
  const channels = context.objects.channels;
  if (channels.length !== 3) return undefined;
  const result: MeshSource[] = [];
  for (const [index, binding] of bindings.entries()) {
    const node = sample.nodes[index];
    if (!exact(node, ["channel_id", "language"]) ||
        node.channel_id !== binding.id || node.language !== binding.code) return undefined;
    const channel = channels.find(item => item.id === node.channel_id);
    if (binding.channel === null) {
      if (channel) return undefined;
      continue;
    }
    const row = sample.sources[index];
    if (channel?.name !== binding.channel ||
        !exact(row, ["channel_id", "original", "retry", "echo", "no_intent"]) ||
        row.channel_id !== node.channel_id ||
        row.echo !== "mapped_echo" || row.no_intent !== "message_content_required") return undefined;
    const original = routes(row.original, index, false);
    const retry = routes(row.retry, index, true);
    if (!original || !retry) return undefined;
    result.push({ channel: channel.name, language: binding.language, code: binding.code, original, retry,
      echo: "translated", noIntent: "unconfirmed" });
  }
  return result;
}
