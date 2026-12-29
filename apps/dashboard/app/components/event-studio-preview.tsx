"use client";

import { useMemo, useState } from "react";
import type { EventStudioExample } from "@/app/lib/event-studio-example";
import { scheduleViews, workshopDraft, workshopSchedule, type OneOffDraft } from "@/app/lib/event-schedule";
import { EventScheduleEditor } from "./event-schedule-editor";
import styles from "./event-studio.module.css";

type View = EventStudioExample["views"][number]["value"];

function jumpTo(id: string) {
  const target = document.getElementById(id);
  target?.focus({ preventScroll: true });
  target?.scrollIntoView({ block: "start" });
}

export function EventStudioPreview({ eventSample }: { eventSample: EventStudioExample }): JSX.Element {
  const [draft, setDraft] = useState<OneOffDraft>(workshopDraft);
  const [selection, setSelection] = useState<View>("card");
  const schedule = useMemo(() => workshopSchedule(draft), [draft]);
  const views = schedule.ok ? scheduleViews(eventSample.views, schedule.times) : [];
  const selected = views.find(view => view.value === selection);

  return (
    <section className={styles.studio} aria-labelledby="studio-heading">
      <header className={styles.heading}>
        <div>
          <h2 id="studio-heading">Event studio</h2>
          <p>Try a one-off schedule for {eventSample.views[0].title}. Nothing is saved or sent.</p>
        </div>
        <button type="button" onClick={() => jumpTo("routing-title")}>
          Routing and targets
          <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24"><path d="M12 4v16m6-6-6 6-6-6" /></svg>
        </button>
      </header>
      <div className={styles.panes}>
        <EventScheduleEditor draft={draft} schedule={schedule} setDraft={setDraft} jump={() => jumpTo("studio-output")} />
        <div className={styles.preview}>
          <section aria-label="Event studio example">
            <fieldset aria-labelledby="example-view-label">
              <legend className={styles.previewHeading}>
                <h3 id="studio-output" tabIndex={-1}>Discord preview</h3>
                <span id="example-view-label">Example view</span>
              </legend>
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
          <p className={styles.hint}>This workshop stays in {eventSample.channelName} when you try other destinations.</p>
          <button className={styles.jump} type="button" onClick={() => jumpTo("workshop-schedule")}>Edit schedule ↑</button>
        </div>
      </div>
    </section>
  );
}
