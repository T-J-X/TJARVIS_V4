"use client";

import { useEffect, useMemo, useState } from "react";
import type { EventStudioExample } from "@/app/lib/event-studio-example";
import {
  discordEventTimestamp, workshopDraft, workshopNoticeMinutes, type OneOffDraft, type WorkshopNotice,
} from "@/app/lib/event-schedule";
import { occurrenceViews, once, workshopPlan, type RepeatDraft } from "@/app/lib/event-series";
import { OccurrencePicker } from "./event-repeat";
import { EventScheduleEditor } from "./event-schedule-editor";
import styles from "./event-studio.module.css";

type View = EventStudioExample["views"][number]["value"];

function jumpTo(id: string) {
  const target = document.getElementById(id);
  target?.focus({ preventScroll: true });
  target?.scrollIntoView({ block: "start" });
}

function MemberTime({ instant, reminder }: { instant: number; reminder: boolean }) {
  // Only the browser knows the member's zone. Keep the offset visible
  // when the local clock repeats or skips an hour.
  const [clock, setClock] = useState<Intl.DateTimeFormat>();
  useEffect(() => {
    setClock(new Intl.DateTimeFormat("en-GB", {
      day: "numeric", month: "short", year: "numeric", hour: "2-digit", minute: "2-digit",
      hourCycle: "h23", timeZoneName: "longOffset",
    }));
  }, []);
  const timestamp = discordEventTimestamp(instant);
  if (!timestamp) return null;
  return (
    <div className={styles.memberTime}>
      {clock && (
        <p>{reminder ? "Reminder" : "Start"} on this device
          <time dateTime={new Date(instant).toISOString()}>{clock.format(instant)}</time>
        </p>
      )}
      <p>Discord shows <code>{timestamp}</code> in each member’s time zone.</p>
    </div>
  );
}

export function EventStudioPreview({ eventSample }: { eventSample: EventStudioExample }): JSX.Element {
  const [draft, setDraft] = useState<OneOffDraft>(workshopDraft);
  const [repeat, setRepeat] = useState<RepeatDraft>(once);
  const [notice, setNotice] = useState<WorkshopNotice>(workshopNoticeMinutes);
  const [index, setIndex] = useState(0);
  const [selection, setSelection] = useState<View>("card");
  const plan = useMemo(() => workshopPlan(draft, repeat, notice), [draft, repeat, notice]);
  const views = occurrenceViews(eventSample.views, plan, index);
  const selected = views.find(view => view.value === selection);
  const slot = plan.ok ? plan.dates[index] : undefined;
  function edit(next: OneOffDraft, pattern: RepeatDraft) {
    setDraft(next);
    setRepeat(pattern);
    setIndex(0);
  }

  return (
    <section className={styles.studio} aria-labelledby="studio-heading">
      <header className={styles.heading}>
        <div>
          <h2 id="studio-heading">Event studio</h2>
          <p>Plan dates for {eventSample.views[0].title}. Nothing is saved or sent.</p>
        </div>
        <button type="button" onClick={() => jumpTo("routing-title")}>
          Routing and targets
          <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24"><path d="M12 4v16m6-6-6 6-6-6" /></svg>
        </button>
      </header>
      <div className={styles.panes}>
        <EventScheduleEditor draft={draft} repeat={repeat} plan={plan} notice={notice} setNotice={setNotice}
          setDraft={next => edit(next, repeat)} setRepeat={pattern => edit(draft, pattern)}
          reset={() => { setNotice(workshopNoticeMinutes); edit(workshopDraft, once); }}
          jump={() => jumpTo("studio-output")} />
        <div className={styles.preview}>
          <h3 id="studio-output" tabIndex={-1}>Discord preview</h3>
          {plan.ok && plan.rule && (
            <OccurrencePicker dates={plan.dates} total={plan.total} zone={draft.zone}
              localTime={draft.start.slice(11)} index={index} choose={setIndex} />
          )}
          <section aria-label="Event studio example">
            <fieldset aria-label="Example view">
              <div className={styles.views}>
                {eventSample.views.map(view => (
                  <label key={view.value}>
                    <input type="radio" name="event-view" value={view.value}
                      checked={view.value === selection} onChange={() => setSelection(view.value)} />
                    <span>{view.label}</span>
                  </label>
                ))}
              </div>
            </fieldset>
            <div className={styles.message} aria-live="polite" aria-atomic="true">
              {selected ? (
                <>
                  <bdi>{eventSample.channelName}</bdi>
                  <h3>{selected.title}</h3>
                  {selected.detail && <p>{selected.detail}</p>}
                  {selected.fields.length > 0 && (
                    <dl>
                      {selected.fields.map(([label, value]) => (
                        <div key={label}>
                          <dt>{label}</dt>
                          <dd>{value}</dd>
                        </div>
                      ))}
                    </dl>
                  )}
                </>
              ) : <p>Check the schedule to see this preview.</p>}
            </div>
          </section>
          {slot && (selected?.value === "card" || selected?.value === "reminder") && (
            <MemberTime instant={selection === "reminder" ? slot.reminder : slot.start}
              reminder={selection === "reminder"} />
          )}
          <p className={styles.hint}>This workshop stays in {eventSample.channelName} when you try other destinations.</p>
          <button className={styles.jump} type="button" onClick={() => jumpTo("workshop-schedule")}>Edit schedule ↑</button>
        </div>
      </div>
    </section>
  );
}
