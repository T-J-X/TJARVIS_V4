"use client";

import { useEffect, useState } from "react";
import {
  calendarLabel, clockLabel, workshopNotices, workshopWeek, type OneOffDraft, type WorkshopNotice,
} from "@/app/lib/event-schedule";
import type { RepeatDraft, WorkshopPlan } from "@/app/lib/event-series";
import { Frequency, RepeatSettings } from "./event-repeat";
import choices from "./event-repeat.module.css";
import styles from "./event-studio.module.css";

function Slot({ field, value, invalid, change }: {
  field: "start" | "end";
  value: string;
  invalid: boolean;
  change: (value: string) => void;
}) {
  const [date, time] = value.split("T");
  const label = field === "start" ? "Start" : "End";
  const error = invalid ? "schedule-error" : undefined;
  return (
    <div className={styles.slot}>
      <label>
        {label} date
        <input type="date" value={date} min="0001-01-01" max="9999-12-31" required
          aria-invalid={invalid} aria-describedby={error}
          onChange={e => change(e.target.value + "T" + time)} />
      </label>
      <label>
        {label} time
        <input type="time" value={time} required aria-invalid={invalid} aria-describedby={error}
          onChange={e => change(date + "T" + e.target.value)} />
      </label>
    </div>
  );
}

function WeekStrip({ start, change }: { start: string; change: (value: string) => void }) {
  const week = workshopWeek(start);
  if (!week) return null;
  const choose = (date: string) => change(date + start.slice(10));
  return (
    <div className={styles.week}>
      <div className={styles.month}>
        <strong>{week.month}</strong>
        <button type="button" aria-label="Previous week" onClick={() => choose(week.previous)}>
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24"><path d="m15 6-6 6 6 6" /></svg>
        </button>
        <button type="button" aria-label="Next week" onClick={() => choose(week.next)}>
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24"><path d="m9 6 6 6-6 6" /></svg>
        </button>
      </div>
      <fieldset>
        <legend className="sr-only">Choose a start date this week</legend>
        <div className={styles.days}>
          {week.days.map(day => (
            <label key={day.date}>
              <input type="radio" name="workshop-day" aria-label={day.name} value={day.date}
                checked={start.startsWith(day.date)} onChange={() => choose(day.date)} />
              <span>{day.name.slice(0, 3)}</span>
              <strong>{day.day}</strong>
            </label>
          ))}
        </div>
      </fieldset>
    </div>
  );
}

export function EventScheduleEditor({ draft, repeat, notice, plan, setDraft, setRepeat, setNotice, reset, jump }: {
  draft: OneOffDraft;
  repeat: RepeatDraft;
  notice: WorkshopNotice;
  setNotice: (minutes: WorkshopNotice) => void;
  plan: WorkshopPlan;
  setDraft: (next: OneOffDraft) => void;
  setRepeat: (next: RepeatDraft) => void;
  reset: () => void;
  jump: () => void;
}) {
  const [zones, setZones] = useState<string[]>([]);
  // Only offer zones supported by this browser. Keep the server and initial
  // client render on the same explicit UTC sample, even across ICU versions.
  useEffect(() => {
    setZones(Intl.supportedValuesOf?.("timeZone").filter(zone => zone !== "UTC") ?? []);
  }, []);
  const issue = plan.ok ? undefined : plan.field;
  const first = plan.ok ? plan.dates[0] : undefined;
  const recurring = repeat.mode !== "once";
  const start = (value: string) => setDraft({ ...draft, start: value });
  return (
    <section className={styles.editor} aria-labelledby="workshop-schedule">
      <header className={styles.editorHeading}>
        <h3 id="workshop-schedule" tabIndex={-1}>Schedule</h3>
        <button type="button" onClick={reset}>Reset schedule</button>
      </header>
      <Frequency repeat={repeat} change={setRepeat} utc={draft.zone === "UTC"} />
      {repeat.mode !== "weekly" && <WeekStrip start={draft.start} change={start} />}
      <Slot field="start" value={draft.start} invalid={issue === "start"} change={start} />
      <label className={styles.optional}>
        <input type="checkbox" checked={draft.end !== undefined}
          onChange={e => setDraft({ ...draft, end: e.target.checked ? draft.start.split("T")[0] + "T" : undefined })} />
        Add end time
      </label>
      {draft.end !== undefined && (
        <Slot field="end" value={draft.end} invalid={issue === "end"}
          change={value => setDraft({ ...draft, end: value })} />
      )}
      <label className={styles.zone}>
        Event time zone
        <select value={draft.zone} disabled={recurring} onChange={e => setDraft({ ...draft, zone: e.target.value })}
          aria-invalid={issue === "zone"} aria-describedby={issue === "zone" ? "schedule-error" : "zone-hint"}>
          <option value="UTC">UTC</option>
          {zones.map(zone => <option key={zone} value={zone}>{zone.replaceAll("_", " ")}</option>)}
        </select>
      </label>
      <p id="zone-hint" className={styles.hint}>
        {draft.zone !== "UTC" && <bdi>{draft.zone.replaceAll("_", " ")}</bdi>}
        {recurring ? "Series use UTC. Choose Once to change the time zone." :
          draft.zone === "UTC" ? "Changing the zone keeps the local time you entered." :
          "Changing the zone keeps the local time you entered. Choose UTC to repeat."}
      </p>
      <RepeatSettings start={draft.start} repeat={repeat} change={setRepeat} plan={plan} />
      <fieldset className={`${choices.frequency} ${choices.notice}`}
        aria-describedby={issue === "notice" ? "schedule-error" : undefined}>
        <legend>Reminder time</legend>
        <div>
          {workshopNotices.map(([minutes, label]) => (
            <label key={minutes}>
              <input type="radio" name="workshop-notice" value={minutes}
                checked={notice === minutes} onChange={() => setNotice(minutes)} />
              {label}
            </label>
          ))}
        </div>
      </fieldset>
      {first && (
        <div className={styles.summary} aria-live="polite" aria-atomic="true">
          <p>{recurring ? "First event in UTC" : "Starts in UTC"}</p>
          <strong data-start={new Date(first.start).toISOString()}>
            {calendarLabel(first.start)} · {clockLabel(first.start)} UTC
          </strong>
          {first.end !== undefined && (
            <span data-end={new Date(first.end).toISOString()}>
              Ends {calendarLabel(first.end)} · {clockLabel(first.end)} UTC
            </span>
          )}
          <span data-reminder={new Date(first.reminder).toISOString()}>
            {recurring ? "First reminder" : "Reminder"} · {calendarLabel(first.reminder)} · {clockLabel(first.reminder)} UTC
          </span>
        </div>
      )}
      {!plan.ok && <p id="schedule-error" role="alert" className={styles.error}>{plan.message}</p>}
      <button className={styles.jump} type="button" disabled={!plan.ok} onClick={jump}>View preview ↓</button>
    </section>
  );
}
