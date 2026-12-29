"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import { copyViews, duplicateSchedule, type ScheduleDraft } from "@/app/lib/event-copy";
import type { EventStudioExample } from "@/app/lib/event-studio-example";
import {
  discordEventTimestamp, workshopDraft, workshopNoticeMinutes,
} from "@/app/lib/event-schedule";
import { occurrenceViews, once, workshopPlan } from "@/app/lib/event-series";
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

const initial: ScheduleDraft = { draft: workshopDraft, repeat: once, notice: workshopNoticeMinutes, index: 0 };

export function EventStudioPreview({ eventSample }: { eventSample: EventStudioExample }): JSX.Element {
  const [original, setOriginal] = useState(initial);
  const [copy, setCopy] = useState<ScheduleDraft>();
  const [editingCopy, setEditingCopy] = useState(false);
  const [selection, setSelection] = useState<View>("card");
  const focusSwitch = useRef(false);
  const current = editingCopy && copy ? copy : original;
  const { draft, repeat, notice, index } = current;
  const plan = useMemo(() => workshopPlan(draft, repeat, notice), [draft, repeat, notice]);
  const examples = editingCopy ? copyViews : eventSample.views;
  const views = occurrenceViews(examples, plan, index);
  const selected = views.find(view => view.value === selection);
  const slot = plan.ok ? plan.dates[index] : undefined;
  const hasCopy = copy !== undefined;

  useEffect(() => {
    if (!focusSwitch.current) return;
    focusSwitch.current = false;
    const button = document.getElementById("schedule-duplicate");
    const id = hasCopy ? "schedule-choice" : button?.matches(":disabled") ? "workshop-schedule" : "schedule-duplicate";
    document.getElementById(id)?.focus();
  }, [hasCopy]);

  function edit(changes: Partial<ScheduleDraft>) {
    const update = editingCopy ? setCopy : setOriginal;
    update({ ...current, ...changes });
  }

  function duplicate() {
    const next = duplicateSchedule(original);
    if (!next || hasCopy) return;
    focusSwitch.current = true;
    setCopy(next);
    setEditingCopy(true);
    setSelection("card");
  }

  function discard() {
    focusSwitch.current = true;
    setCopy(undefined);
    setEditingCopy(false);
  }

  return (
    <section className={styles.studio} aria-labelledby="studio-heading">
      <header className={styles.heading}>
        <div>
          <h2 id="studio-heading">Event studio</h2>
          <p>Plan dates for {editingCopy ? "a new event" : examples[0].title}. Nothing is saved or sent.</p>
        </div>
        <button type="button" onClick={() => jumpTo("routing-title")}>
          Routing and targets
          <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24"><path d="M12 4v16m6-6-6 6-6-6" /></svg>
        </button>
      </header>
      <div className={styles.copies}>
        {copy ? (
          <>
            <label className={styles.zone}>Editing schedule
              <select id="schedule-choice" value={editingCopy ? "copy" : "original"}
                onChange={event => setEditingCopy(event.target.value === "copy")}>
                <option value="original">Original</option>
                <option value="copy">Copy</option>
              </select>
            </label>
            <button type="button" onClick={discard}>Discard copy</button>
          </>
        ) : (
          <>
            <button id="schedule-duplicate" type="button" disabled={!plan.ok} onClick={duplicate}
              aria-describedby="duplicate-help">Duplicate schedule</button>
            <p className={styles.hint} id="duplicate-help">Copy dates and reminder settings without a destination or signups.</p>
          </>
        )}
      </div>
      <div className={styles.panes}>
        <EventScheduleEditor draft={draft} repeat={repeat} plan={plan} notice={notice} setNotice={next => edit({ notice: next })}
          setDraft={next => edit({ draft: next, index: 0 })} setRepeat={pattern => edit({ repeat: pattern, index: 0 })}
          reset={() => edit(initial)}
          jump={() => jumpTo("studio-output")} />
        <div className={styles.preview}>
          <h3 id="studio-output" tabIndex={-1}>Discord preview</h3>
          {plan.ok && plan.rule && (
            <OccurrencePicker dates={plan.dates} total={plan.total} zone={draft.zone}
              localTime={draft.start.slice(11)} index={index} choose={next => edit({ index: next })} />
          )}
          <section aria-label="Event studio example">
            <fieldset aria-label="Example view">
              <div className={styles.views}>
                {examples.map(view => (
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
                  <bdi>{editingCopy ? "No destination" : eventSample.channelName}</bdi>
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
          <p className={styles.hint}>{editingCopy
            ? "The copy stays separate from the destination picker."
            : <>This workshop stays in {eventSample.channelName} when you try other destinations.</>}</p>
          <button className={styles.jump} type="button" onClick={() => jumpTo("workshop-schedule")}>Edit schedule ↑</button>
        </div>
      </div>
    </section>
  );
}
