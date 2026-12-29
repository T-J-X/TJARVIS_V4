import type { EventStudioExample } from "./event-studio-example";
import {
  calendarLabel, clockLabel, resolveEventMinute, scheduleViews, workshopSchedule,
  type OneOffDraft, type WorkshopNotice, type WorkshopTimes,
} from "./event-schedule";

export const weekNames = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"] as const;
export type RepeatDraft = {
  mode: "once" | "daily" | "weekly";
  interval: string;
  count: string;
  ongoing?: boolean;
  extraDays: readonly number[];
};

export const once: RepeatDraft = { mode: "once", interval: "1", count: "6", extraDays: [] };

type Invalid = {
  ok: false;
  field: keyof OneOffDraft | "interval" | "count" | "mode" | "notice";
  message: string;
};
export type WorkshopPlan = Invalid | {
  ok: true;
  dates: WorkshopTimes[];
  total: number | null;
  rule?: string;
};

const day = 86_400_000;
const weekday = (instant: number) => (new Date(instant).getUTCDay() + 6) % 7;

export function anchorDay(local: string) {
  const resolved = resolveEventMinute(local, "UTC");
  return resolved.ok ? weekday(resolved.instant) : undefined;
}

function positive(text: string) {
  if (typeof text !== "string" || !/^[1-9][0-9]{0,9}$/.test(text)) return undefined;
  const value = Number(text);
  return value <= 2_147_483_647 ? value : undefined;
}

function anniversary(start: number) {
  const upper = new Date(start);
  const month = upper.getUTCMonth();
  upper.setUTCFullYear(upper.getUTCFullYear() + 1);
  // When February 29 rolls into March, clip to the last day of February.
  if (upper.getUTCMonth() !== month) upper.setUTCDate(0);
  return upper.getTime();
}

// This editor simulates the clock at the first start, never at a client-
// supplied delivery time. Only its bounded, forward-looking dates are
// displayed. The shared test vectors compare the UTC subset with Rust.
export function workshopPlan(draft: OneOffDraft, repeat: RepeatDraft, notice?: WorkshopNotice): WorkshopPlan {
  function resolve(row: OneOffDraft): ReturnType<typeof workshopSchedule> {
    const result = workshopSchedule(row, notice);
    if (!result.ok && repeat.mode !== "once" && result.field === "start" &&
        (result.issue === "gap" || result.issue === "fold")) {
      return { ...result, message: row.start.slice(0, 10) + " · " + result.message };
    }
    return result;
  }

  const first = resolve(draft);
  if (!first.ok) return first;
  const { times } = first;
  if (repeat.mode === "once") return { ok: true, dates: [times], total: 1 };
  const weekly = repeat.mode === "weekly";
  if ((!weekly && repeat.mode !== "daily") ||
      (repeat.ongoing !== undefined && typeof repeat.ongoing !== "boolean") ||
      !Array.isArray(repeat.extraDays) ||
      (!weekly && repeat.extraDays.length > 0) || repeat.extraDays.length > 7 ||
      new Set(repeat.extraDays).size !== repeat.extraDays.length ||
      !Array.from(repeat.extraDays).every(d => Number.isInteger(d) && d >= 0 && d < 7)) {
    return { ok: false, field: "mode", message: "Choose a valid repeat schedule." };
  }

  const interval = positive(repeat.interval);
  // Only an explicit choice can omit COUNT. Invalid numeric input
  // must never turn a finite draft into an ongoing one.
  const total = repeat.ongoing === true ? null : positive(repeat.count);
  if (!interval) return { ok: false, field: "interval", message: "Enter a whole interval from 1 to 2,147,483,647." };
  if (total === undefined) return { ok: false, field: "count", message: "Enter a total from 1 to 2,147,483,647 events." };

  // Advance the validated local calendar on a neutral axis. Its Monday
  // can still be Sunday in UTC. Only resolve dates selected by the rule.
  const wallStart = Date.parse(draft.start + ":00.000Z");
  const anchor = weekday(wallStart);
  const days = new Set([...repeat.extraDays, anchor]);
  const byDay = weekNames.filter((_, i) => days.has(i)).map(name => name.slice(0, 2).toUpperCase());
  const rule = `FREQ=${repeat.mode.toUpperCase()};INTERVAL=${interval}` +
    (total === null ? "" : ";COUNT=" + total) +
    (weekly ? ";BYDAY=" + byDay.join(",") : "");
  const dates: WorkshopTimes[] = [];
  // A UTC date rollover near leap day can put the planner's cutoff
  // before the local anniversary. Respect both limits.
  const upper = anniversary(times.start);
  const wallUpper = anniversary(wallStart);
  const overflow: Invalid = total === null
    ? { ok: false, field: "start", message: "The preview goes beyond year 9999. Choose an earlier start or set a total." }
    : { ok: false, field: "count", message: "This series goes beyond year 9999. Use fewer events or an earlier date." };
  for (let i = 0; i < 366 && (total === null || dates.length < total); i++) {
    const wall = wallStart + i * day;
    if (wall >= wallUpper) break;
    const week = Math.floor((i + anchor) / 7);
    if (weekly ? week % interval !== 0 || !days.has(weekday(wall)) : i % interval !== 0) continue;
    if (new Date(wall).getUTCFullYear() > 9999) return overflow;

    let start = i === 0 ? times.start : wall;
    if (i > 0 && draft.zone !== "UTC") {
      const next = resolve({ start: new Date(wall).toISOString().slice(0, 16), zone: draft.zone });
      if (!next.ok) return next;
      start = next.times.start;
    }
    if (start >= upper) break;

    // Preserve elapsed duration and notice even on 23- or 25-hour days.
    const shift = start - times.start;
    const slot: WorkshopTimes = { start, reminder: times.reminder + shift };
    if (times.end !== undefined) slot.end = times.end + shift;
    if (new Date(slot.end ?? start).getUTCFullYear() > 9999) return overflow;
    dates.push(slot);
  }
  return { ok: true, dates, total, rule };
}

// An occurrence has its own signups. Never copy the one-off workshop's
// counts into a series or infer that an unobserved queue is empty.
export function occurrenceViews(views: EventStudioExample["views"], plan: WorkshopPlan, index: number) {
  if (!plan.ok || !Number.isInteger(index) || index < 0 || index >= plan.dates.length) return [];
  const times = plan.dates[index];
  const rendered = scheduleViews(views, times);
  if (plan.rule === undefined) return rendered;
  return rendered.map((view): typeof view => {
    if (view.value !== "signup" && view.value !== "waitlist") return view;
    const subject = view.value === "signup" ? "signup" : "waitlist";
    return {
      ...view,
      detail: `No ${subject} data is available for this occurrence.`,
      fields: [["Date", calendarLabel(times.start)], ["Starts", clockLabel(times.start) + " UTC"]],
    };
  });
}
