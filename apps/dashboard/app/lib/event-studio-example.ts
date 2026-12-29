import { operationsGuildId, type DashboardContext } from "./dashboard-data";
import { eventDestinations } from "./events-example";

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

// One fixed server example. The two times are independent display values.
// No clock, scheduling rule, attendee list or saved draft is involved.
const sample = {
  guildId: operationsGuildId,
  moduleId: "events",
  channelName: "#announcements",
  aliasName: "primary-events",
  title: "Paper plane workshop",
  description: "Fold a glider and compare flight times.",
  date: "Sat 13 Feb 2027",
  start: "18:00 UTC",
  reminder: "17:45 UTC",
  responses: { going: 8, maybe: 3, declined: 1, waitlisted: 2 },
} as const;

export function eventStudioExample(context: DashboardContext, moduleId: string): EventStudioExample | undefined {
  if (moduleId !== sample.moduleId || context?.guild?.id !== sample.guildId) return undefined;
  // Reuse the server's placeholder, card, health and exact target checks.
  // A matching alias elsewhere in the discovery list cannot supply this example.
  const targets = eventDestinations(context, moduleId);
  const channel = targets?.channels.find(({ name }) => name === sample.channelName);
  if (!channel?.aliases.includes(sample.aliasName)) return undefined;

  const { title, description, date, start, reminder, responses } = sample;
  const waitlisted = String(responses.waitlisted);
  return {
    channelName: channel.name,
    views: [
      {
        value: "card",
        label: "Event card",
        title,
        detail: description,
        fields: [["Date", date], ["Starts", start]],
      },
      {
        value: "channel",
        label: "Channel line",
        title: `${title} · ${date} · ${start}`,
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
        detail: `${title} starts at ${start}.`,
        fields: [["Date", date], ["Reminder", reminder]],
      },
    ],
  };
}
