import { getGuildContext, operationsGuildId, type DashboardContext } from "./dashboard-data";

// Only the synthetic operations workspace has this sample draft. The client
// gets display values, never channel IDs, replies, staff notes or history.
const draft = {
  guildId: operationsGuildId,
  moduleId: "tickets-and-transcripts",
  channelId: "c-1",
  format: "Markdown",
  topics: [
    {
      value: "general",
      label: "General help",
      button: "Ask a question",
      title: "Question title",
      details: "Additional context",
      guidance: "Goal and steps tried",
    },
    {
      value: "access",
      label: "Server access",
      button: "Get access help",
      title: "Access issue",
      details: "Expected access",
      guidance: "Missing access and steps tried",
    },
  ],
} as const;

export function ticketExample(context: DashboardContext, moduleId: string) {
  const { guild, setup, objects, modules } = context;
  if (
    moduleId !== draft.moduleId || guild.id !== draft.guildId ||
    setup?.placeholder !== true || setup.guildId !== draft.guildId ||
    objects?.guildId !== draft.guildId
  ) return undefined;

  // Accept only this workspace's synthetic collection. A channel ID can
  // recur in another fixture and a copied guild label is no proof of origin.
  const source = getGuildContext(draft.guildId);
  if (objects !== source?.objects || setup !== source.setup || modules !== source.modules) return undefined;

  const cards = modules.filter((item) => item.moduleId === moduleId);
  if (cards.length !== 1 || cards[0].launchStatus !== "Launch" || cards[0].status?.state !== "disabled") {
    return undefined;
  }
  const channels = objects.channels.filter((item) => item.id === draft.channelId);
  if (channels.length !== 1 || !channels[0].name?.trim()) return undefined;

  return { channelName: channels[0].name, topics: draft.topics, format: draft.format };
}

export type TicketExample = NonNullable<ReturnType<typeof ticketExample>>;
