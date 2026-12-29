"use client";

import { useMemo } from "react";
import { calendarLabel, type WorkshopTimes } from "@/app/lib/event-schedule";
import { anchorDay, weekNames, type RepeatDraft, type WorkshopPlan } from "@/app/lib/event-series";
import styles from "./event-repeat.module.css";

type Repeats = {
  repeat: RepeatDraft;
  change: (next: RepeatDraft) => void;
};

export function Frequency({ repeat, change }: Repeats) {
  return (
    <fieldset className={styles.frequency} aria-describedby="zone-hint">
      <legend className="sr-only">Repeat schedule</legend>
      <div>
        {(["once", "daily", "weekly"] as const).map(mode => (
          <label key={mode}>
            <input type="radio" name="workshop-repeat" value={mode}
              checked={repeat.mode === mode}
              onChange={() => change({ ...repeat, mode, ongoing: mode !== "once" && repeat.ongoing, extraDays: [] })} />
            {mode === "once" ? "Once" : mode === "daily" ? "Daily" : "Weekly"}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

export function RepeatSettings({ repeat, change, start, plan }: Repeats & {
  start: string;
  plan: WorkshopPlan;
}) {
  if (repeat.mode === "once") return null;
  const fixed = anchorDay(start);
  const weekly = repeat.mode === "weekly";
  function toggle(day: number) {
    const days = repeat.extraDays;
    const extraDays = days.includes(day) ? days.filter(d => d !== day) : [...days, day];
    change({ ...repeat, extraDays });
  }
  return (
    <div className={styles.pattern}>
      <div className={styles.numbers}>
        {(["interval", "count"] as const).map(key => {
          const invalid = !plan.ok && plan.field === key;
          const inactive = key === "count" && repeat.ongoing === true;
          return (
            <label key={key}>
              {key === "count" ? "Total events" : weekly ? "Every (weeks)" : "Every (days)"}
              <input type="text" inputMode="numeric" value={inactive ? "" : repeat[key]} autoComplete="off"
                disabled={inactive} placeholder={inactive ? "No limit" : undefined} required={!inactive}
                aria-invalid={invalid} aria-describedby={invalid ? "schedule-error" : undefined}
                onChange={e => change({ ...repeat, [key]: e.target.value })} />
            </label>
          );
        })}
      </div>
      <label className={styles.ongoing}>
        <input type="checkbox" checked={repeat.ongoing === true}
          onChange={e => change({ ...repeat, ongoing: e.target.checked })} />
        No end date for this series
      </label>
      {weekly && (
        <fieldset aria-describedby="repeat-hint">
          <legend>Repeat on</legend>
          <div className={styles.days}>
            {weekNames.map((name, day) => (
              <label key={name}>
                <input type="checkbox" aria-label={name} disabled={day === fixed}
                  checked={day === fixed || repeat.extraDays.includes(day)} onChange={() => toggle(day)} />
                <span aria-hidden="true">{name.slice(0, 2)}</span>
              </label>
            ))}
          </div>
          <p id="repeat-hint">{fixed === undefined ? "Choose a start date and time." :
            `The first event is on ${weekNames[fixed]}, so that day stays selected.`}</p>
        </fieldset>
      )}
    </div>
  );
}

export function OccurrencePicker({ dates, total, zone, localTime, index, choose }: {
  dates: WorkshopTimes[];
  total: number | null;
  zone: string;
  localTime: string;
  index: number;
  choose: (next: number) => void;
}) {
  const labels = useMemo(() => dates.map(row => calendarLabel(row.start, zone)), [dates, zone]);
  const first = Math.max(0, Math.min(dates.length - 6, Math.floor(index / 6) * 6));
  const showRange = total === null || total > dates.length;
  const hints = [zone !== "UTC" && "occurrence-zone", showRange && "repeat-range"].filter(Boolean).join(" ");
  return (
    <div className={styles.occurrences}>
      <div className={styles.caption}>
        <label htmlFor="workshop-occurrence">Preview date</label>
        <span aria-live="polite" aria-atomic="true">
          Event {index + 1}{total === null ? " · Ongoing" : " of " + total.toLocaleString("en-US")}
        </span>
      </div>
      <div className={styles.rail}>
        <button type="button" aria-label="Previous occurrence" onClick={() => choose(index - 1)} disabled={index === 0}>
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24"><path d="m15 6-6 6 6 6" /></svg>
        </button>
        <select id="workshop-occurrence" value={index} onChange={e => choose(Number(e.target.value))}
          aria-describedby={hints || undefined}>
          {labels.map((label, i) => <option key={dates[i].start} value={i}>{label}</option>)}
        </select>
        <button type="button" aria-label="Next occurrence" onClick={() => choose(index + 1)} disabled={index === dates.length - 1}>
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24"><path d="m9 6 6 6-6 6" /></svg>
        </button>
      </div>
      {zone !== "UTC" && (
        <p id="occurrence-zone">Starts at {localTime} in <bdi>{zone.replaceAll("_", " ")}</bdi>.</p>
      )}
      {dates.length > 1 && (
        <div className={styles.nearby} role="group" aria-label="Nearby dates">
          {labels.slice(first, first + 6).map((label, offset) => {
            const i = first + offset;
            const [weekday, day, month] = label.split(" ");
            return (
              <button type="button" key={dates[i].start} aria-pressed={i === index}
                aria-label={`Preview ${label}`} onClick={() => choose(i)}>
                <span>{weekday}</span>
                <strong>{day} {month}</strong>
              </button>
            );
          })}
        </div>
      )}
      {showRange && (
        <p id="repeat-range">Showing {dates.length} {dates.length === 1 ? "date" : "dates"} in the first 12 months.</p>
      )}
    </div>
  );
}
