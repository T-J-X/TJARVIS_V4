import type { EventStudioExample } from "./event-studio-example";

// Local interpretation only. These are the workshop's sample values, not
// a minimum notice period, server settings or an instruction to enqueue.
export type OneOffDraft = { start: string; end?: string; zone: string };
export const workshopDraft: Readonly<OneOffDraft> = { start: "2027-02-13T18:00", zone: "UTC" };
export const workshopNotices = [
  [1440, "24 hours before"],
  [60, "1 hour before"],
  [15, "15 minutes before"],
  [0, "At event start"],
] as const;
export type WorkshopNotice = typeof workshopNotices[number][0];
export const workshopNoticeMinutes: WorkshopNotice = 15;

type Issue = "invalid" | "zone" | "gap" | "fold" | "order";
type Resolved = { ok: true; instant: number } | { ok: false; issue: Issue };
export type WorkshopTimes = { start: number; end?: number; reminder: number };
type Schedule = { ok: true; times: WorkshopTimes } |
  { ok: false; issue: Issue; field: keyof OneOffDraft | "notice"; message: string };

const minute = 60_000;

function wallClock(format: Intl.DateTimeFormat, instant: number) {
  const parts = Object.fromEntries(format.formatToParts(instant).map(part => [part.type, part.value]));
  // setUTCFullYear also handles 1–99 without the 1900 adjustment in Date.UTC.
  const wall = new Date(0);
  const year = parts.era === "BC" ? 1 - Number(parts.year) : Number(parts.year);
  wall.setUTCFullYear(year, Number(parts.month) - 1, Number(parts.day));
  wall.setUTCHours(Number(parts.hour), Number(parts.minute), Number(parts.second), 0);
  return wall.getTime();
}

// Invert the zone's display clock. Sample both sides of a transition,
// then round-trip every candidate including non-hour offsets. A spring
// gap has zero matches. A repeated autumn minute has two.
export function resolveEventMinute(local: string, zone: string): Resolved {
  if (typeof local !== "string" || !/^\d{4}-\d\d-\d\dT\d\d:\d\d$/.test(local) || local.startsWith("0000")) {
    return { ok: false, issue: "invalid" };
  }
  const wall = Date.parse(local + ":00.000Z");
  if (!Number.isFinite(wall) || new Date(wall).toISOString().slice(0, 16) !== local) {
    return { ok: false, issue: "invalid" };
  }
  if (zone === "UTC") return { ok: true, instant: wall };
  if (typeof zone !== "string" || !/^[A-Za-z_]+(?:\/[A-Za-z0-9._+-]+)+$/.test(zone)) {
    return { ok: false, issue: "zone" };
  }

  let format: Intl.DateTimeFormat;
  try {
    format = new Intl.DateTimeFormat("en-GB", {
      timeZone: zone, calendar: "gregory", era: "short", numberingSystem: "latn", hourCycle: "h23",
      year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit",
    });
  } catch {
    return { ok: false, issue: "zone" };
  }
  const offsets = new Set<number>();
  for (let hours = -24; hours <= 24; hours++) {
    const probe = wall + hours * 60 * minute;
    offsets.add(wallClock(format, probe) - probe);
  }
  const matches = Array.from(offsets, offset => wall - offset)
    .filter(candidate => wallClock(format, candidate) === wall);
  if (matches.length !== 1) return { ok: false, issue: matches.length ? "fold" : "gap" };
  return { ok: true, instant: matches[0] };
}

function invalid(field: "start" | "end", issue: Issue): Schedule {
  const messages = {
    invalid: `Enter a valid ${field} date and time.`,
    zone: "Choose a supported time zone.",
    gap: `The ${field} time does not exist in this zone. Choose a time outside the clock change.`,
    fold: `The ${field} time occurs twice in this zone. Choose a different time or enter the intended time in UTC.`,
    order: "Choose an end time after the start.",
  };
  return { ok: false, issue, field: issue === "zone" ? "zone" : field, message: messages[issue] };
}

export function workshopSchedule(draft: OneOffDraft, notice: WorkshopNotice = workshopNoticeMinutes): Schedule {
  const start = resolveEventMinute(draft.start, draft.zone);
  if (!start.ok) return invalid("start", start.issue);
  if (!workshopNotices.some(([minutes]) => notice === minutes)) {
    return { ok: false, issue: "invalid", field: "notice", message: "Choose a listed reminder time." };
  }
  // Subtract elapsed minutes from the resolved instant, even across a
  // clock change. This preview never replaces a stored reminder's due time.
  const times: WorkshopTimes = { start: start.instant, reminder: start.instant - notice * minute };
  if (draft.end !== undefined) {
    const end = resolveEventMinute(draft.end, draft.zone);
    if (!end.ok) return invalid("end", end.issue);
    if (end.instant <= start.instant) return invalid("end", "order");
    times.end = end.instant;
  }
  return { ok: true, times };
}

export function calendarLabel(instant: number, zone = "UTC") {
  return new Intl.DateTimeFormat("en-GB", {
    timeZone: zone, weekday: "short", day: "numeric", month: "short", year: "numeric",
    era: new Date(instant).getUTCFullYear() < 1 ? "short" : undefined,
  }).format(instant).replace(",", "");
}

export function clockLabel(instant: number) {
  // Some historical zone offsets include seconds. Keep those instants exact.
  const time = new Date(instant).toISOString().split("T")[1];
  return time.slice(0, time.slice(6, 8) === "00" ? 5 : 8);
}

// Discord uses whole seconds. Keep the chosen instant without parsing a
// displayed clock or rounding a reminder across a clock change.
export function discordEventTimestamp(instant: number) {
  if (!Number.isSafeInteger(instant) || instant % 1000 !== 0) return undefined;
  const year = new Date(instant).getUTCFullYear();
  if (!(year >= 1 && year <= 9999)) return undefined;
  return `<t:${instant / 1000}:F>`;
}

type WorkshopViews = EventStudioExample["views"];

// Only the three time-dependent views change. The fixed signup counts and
// waitlist remain examples. The channel and destination picker are separate.
export function scheduleViews(views: WorkshopViews, times: WorkshopTimes): WorkshopViews {
  const title = views[0].title;
  const date = calendarLabel(times.start);
  const start = clockLabel(times.start) + " UTC";
  const end = times.end;
  const ends = end === undefined ? "" :
    (calendarLabel(end) === date ? "" : calendarLabel(end) + " · ") + clockLabel(end) + " UTC";
  const reminderDate = calendarLabel(times.reminder);
  return views.map((view): WorkshopViews[number] => {
    switch (view.value) {
      case "card":
        return { ...view, fields: ends
          ? [["Date", date], ["Starts", start], ["Ends", ends]]
          : [["Date", date], ["Starts", start]] };
      case "channel":
        return { ...view, title: `${title} · ${date} · ${start}${ends ? " – " + ends : ""}` };
      case "reminder":
        return {
          ...view,
          detail: `${title} starts ${date === reminderDate ? "" : "on " + date + " "}at ${start}.`,
          fields: [["Date", reminderDate], ["Reminder", clockLabel(times.reminder) + " UTC"]],
        };
      default:
        return view;
    }
  });
}

// The strip represents local calendar dates, independent of the device zone.
// Date arithmetic happens on a UTC calendar so a day never loses an hour.
export function workshopWeek(start: string) {
  const date = start.slice(0, 10);
  const day = 24 * 60 * minute;
  const at = Date.parse(date + "T00:00:00Z");
  if (!Number.isFinite(at) || new Date(at).toISOString().slice(0, 10) !== date) return undefined;
  const monday = at - ((new Date(at).getUTCDay() + 6) % 7) * day;
  const dayValue = (when: number) => new Date(when).toISOString().slice(0, 10);
  if (new Date(monday - 7 * day).getUTCFullYear() < 1 || new Date(monday + 13 * day).getUTCFullYear() > 9999) {
    return undefined;
  }
  const days = Array.from({ length: 7 }, (_, index) => {
    const instant = monday + index * day;
    return { date: dayValue(instant), day: new Date(instant).getUTCDate(), name: calendarLabel(instant) };
  });
  const month = new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric", timeZone: "UTC" });
  return { month: month.format(at), previous: dayValue(at - 7 * day), next: dayValue(at + 7 * day), days };
}
