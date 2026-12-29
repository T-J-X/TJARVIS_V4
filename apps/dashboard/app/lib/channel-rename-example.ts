import { getGuildContext, operationsGeneralChannelId, operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleObjectNames } from "./destination-example";
import { exampleTargets } from "./example-targets";
import snapshot from "./channel-rename.sample.json";

const draft = {
  guildId: operationsGuildId,
  moduleId: "dynamic-channel-names",
  channelId: operationsGeneralChannelId,
} as const;

// These describe four fixed observations. No timer, renderer, Discord reset
// estimate or delivery decision runs in the dashboard.
const scenarios = [
  { label: "Waiting", note: "The refresh interval is still running." },
  { label: "Same name", note: "The proposed name already matches the channel. Skip this update." },
  { label: "Rate check", note: "Clearance is missing. The interval cannot tell us when Discord will allow an update." },
  { label: "Interval met", note: "The interval has elapsed. A real update would need fresh permission and rate checks." },
] as const;

type Observation = (typeof snapshot.examples)[number];

function shape(item: object, fields: string[]) {
  return !!item && typeof item === "object" && !Array.isArray(item) &&
    Object.keys(item).length === fields.length && fields.every(name => Object.hasOwn(item, name));
}

// Accept the reviewed examples only. The Rust test compares every field
// against the module and checks candidate selection separately.
function matches(row: Observation, position: number) {
  return shape(row, ["proposed_name", "minimum_seconds", "remaining_seconds", "name_changed", "rate_limits_clear"]) &&
    row.proposed_name === (position === 1 ? "#general" : "#general-18-30") &&
    row.name_changed === (position !== 1) && row.rate_limits_clear === (position !== 2) &&
    row.minimum_seconds === (position === 0 || position === 3 ? 900 : 600) &&
    row.remaining_seconds === (position === 0 ? 300 : 0);
}

export function channelRenameExample(context: DashboardContext, moduleId: string) {
  if (
    !context || moduleId !== draft.moduleId || !context.guild ||
    context.guild !== getGuildContext(draft.guildId)?.guild ||
    !shape(snapshot, ["guild_id", "module_id", "channel_id", "current_name", "examples"]) ||
    snapshot.guild_id !== draft.guildId || snapshot.module_id !== moduleId ||
    snapshot.channel_id !== draft.channelId ||
    snapshot.current_name !== "#general" || !Array.isArray(snapshot.examples) ||
    snapshot.examples.length !== scenarios.length ||
    !Array.isArray(context.modules) || !Array.from(context.modules).every(item => item && typeof item.moduleId === "string") ||
    !context.objects || !exampleObjectNames(context.objects.channels)
  ) return undefined;

  const targets = exampleTargets(context, moduleId, draft);
  const card = context.modules.find(item => item.moduleId === moduleId);
  if (!targets || targets.channelName !== snapshot.current_name || card?.status?.enabled !== false ||
    !scenarios.every((_, index) => matches(snapshot.examples[index], index))) return undefined;

  return {
    current: targets.channelName,
    views: scenarios.map((scenario, index) => {
      const row = snapshot.examples[index];
      return {
        ...scenario,
        proposed: row.proposed_name,
        interval: row.minimum_seconds / 60 + " min",
        remaining: row.remaining_seconds / 60 + " min",
        clearance: row.rate_limits_clear ? "Clear" : "Unavailable",
      };
    }),
  };
}

export type ChannelRenameExample = NonNullable<ReturnType<typeof channelRenameExample>>;
