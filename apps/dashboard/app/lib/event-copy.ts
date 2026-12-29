import type { OneOffDraft, WorkshopNotice } from "./event-schedule";
import { once, workshopPlan, type RepeatDraft } from "./event-series";
import type { EventStudioExample } from "./event-studio-example";

export type ScheduleDraft = {
  draft: OneOffDraft;
  repeat: RepeatDraft;
  notice: WorkshopNotice;
  index: number;
};

// Copy only time settings. A saved event, roster, viewer or destination
// has no place in a new local draft. Revalidate even for a button click.
export function duplicateSchedule({ draft, repeat, notice }: ScheduleDraft): ScheduleDraft | undefined {
  if (notice === undefined || !workshopPlan(draft, repeat, notice).ok) return undefined;
  const { start, end, zone } = draft;
  const { mode, count, interval, ongoing, extraDays } = repeat;
  return {
    draft: end === undefined ? { start, zone } : { start, zone, end },
    repeat: mode === "once" ? { ...once, extraDays: [] } : {
      mode, interval, count: ongoing ? once.count : count, ongoing, extraDays: [...extraDays],
    },
    notice,
    index: 0,
  };
}

// Build fresh view data without reading the example's title, description,
// destinations, response totals or rendered text.
export const copyViews: EventStudioExample["views"] = [
  { value: "card", label: "Event card", title: "New event", detail: "", fields: [] },
  { value: "channel", label: "Channel line", title: "New event", detail: "", fields: [] },
  { value: "signup", label: "Signups", title: "Signups", detail: "No signup data is available.", fields: [] },
  { value: "waitlist", label: "Waitlist", title: "Waitlist", detail: "No waitlist data is available.", fields: [] },
  { value: "reminder", label: "Reminder", title: "Reminder", detail: "", fields: [] },
];
