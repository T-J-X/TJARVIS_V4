import { operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleTargets } from "./example-targets";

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
  const targets = exampleTargets(context, moduleId, draft);
  if (!targets) return undefined;
  return { channelName: targets.channelName, topics: draft.topics, format: draft.format };
}

export type TicketExample = NonNullable<ReturnType<typeof ticketExample>>;
