import { operationsGuildId, type DashboardContext } from "./dashboard-data";
import { eventDestinations } from "./events-example";
import { scheduleViews, workshopDraft, workshopSchedule } from "./event-schedule";

export type EventStudioExample = {
  channelName: string;
  views: readonly {
    value: "card" | "channel" | "signup" | "waitlist" | "reminder";
    label: string;
    title: string;
    detail: string;
    fields: readonly (readonly [string, string])[];
  }[];
};

// One synthetic workshop. The time editor never receives routing identifiers.
const sample = {
  guildId: operationsGuildId,
  moduleId: "events",
  channelName: "#announcements",
  aliasName: "primary-events",
  title: "Paper plane workshop",
  description: "Fold a glider and compare flight times.",
  responses: { going: 8, maybe: 3, declined: 1, waitlisted: 2 },
} as const;

export function eventStudioExample(context: DashboardContext, moduleId: string): EventStudioExample | undefined {
  if (moduleId !== sample.moduleId || context?.guild?.id !== sample.guildId) return undefined;
  // Reuse the server's placeholder, card, health and exact target checks.
  // A matching alias elsewhere in the discovery list cannot supply this example.
  const targets = eventDestinations(context, moduleId);
  const channel = targets?.channels.find(({ name }) => name === sample.channelName);
  if (!channel?.aliases.includes(sample.aliasName)) return undefined;

  const schedule = workshopSchedule(workshopDraft);
  if (!schedule.ok) return undefined;
  const { title, description, responses } = sample;
  const waitlisted = String(responses.waitlisted);
  return {
    channelName: channel.name,
    views: scheduleViews([
      {
        value: "card",
        label: "Event card",
        title,
        detail: description,
        fields: [],
      },
      {
        value: "channel",
        label: "Channel line",
        title,
        detail: "",
        fields: [],
      },
      {
        value: "signup",
        label: "Signups",
        title: "Signup responses",
        detail: title,
        fields: [
          ["Going", String(responses.going)],
          ["Maybe", String(responses.maybe)],
          ["Declined", String(responses.declined)],
          ["Waitlisted", waitlisted],
        ],
      },
      {
        value: "waitlist",
        label: "Waitlist",
        title: "Workshop waitlist",
        detail: "This example assigns no seats or queue positions.",
        fields: [["Event", title], ["Waitlisted", waitlisted]],
      },
      {
        value: "reminder",
        label: "Reminder",
        title: "Workshop reminder",
        detail: "",
        fields: [],
      },
    ], schedule.times),
  };
}
