"use client";

import { useState } from "react";
import type { EventStudioExample } from "@/app/lib/event-studio-example";

type View = EventStudioExample["views"][number]["value"];

export function EventStudioPreview({ eventSample }: { eventSample: EventStudioExample }): JSX.Element {
  const [selection, setSelection] = useState<View>("card");
  const { channelName, views } = eventSample;
  const selected = views.find((view) => view.value === selection) ?? views[0];

  return (
    <section className="app-card [overflow-wrap:anywhere]" aria-labelledby="event-studio-title">
      <h2 id="event-studio-title" className="section-title">Event studio example</h2>
      <p className="section-subtitle">
        This example stays in {channelName} as you try other destinations. Nothing is saved or sent.
      </p>
      <div className="-mx-2 mt-4 grid grid-cols-1 items-start gap-4 sm:mx-0 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]">
        <fieldset className="min-w-0">
          <legend className="text-sm font-medium text-slate-300">Example view</legend>
          <div className="mt-2 grid grid-cols-[repeat(auto-fit,minmax(min(100%,8rem),1fr))] gap-2 lg:grid-cols-1">
            {views.map((view) => (
              <label
                key={view.value}
                className={`flex min-h-11 min-w-0 cursor-pointer items-center gap-[8px] rounded-lg border px-[8px] py-2 text-sm font-semibold ${
                  view.value === selection
                    ? "border-cyan-300 bg-cyan-300/10 text-cyan-100"
                    : "border-slate-700 text-slate-200 hover:border-slate-500"
                }`}
              >
                <input
                  type="radio"
                  name="event-view"
                  value={view.value}
                  checked={view.value === selection}
                  onChange={() => setSelection(view.value)}
                  className="h-[20px] w-[20px] shrink-0 cursor-pointer accent-cyan-300 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-200"
                />
                <span className="min-w-0">{view.label}</span>
              </label>
            ))}
          </div>
        </fieldset>
        <div
          aria-live="polite"
          aria-atomic="true"
          className="min-w-0 rounded-xl border border-l-4 border-slate-700 border-l-cyan-300 bg-slate-950/60 p-[14px] sm:p-5"
        >
          <bdi className="block text-sm font-medium text-cyan-200">{channelName}</bdi>
          <h3 className="mt-2 text-lg font-semibold leading-snug text-slate-50">{selected.title}</h3>
          {selected.detail ? <p className="mt-2 text-sm leading-relaxed text-slate-300">{selected.detail}</p> : null}
          {selected.fields.length ? (
            <dl className="mt-4 grid grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))] gap-3 border-t border-slate-700 pt-4">
              {selected.fields.map(([label, value]) => (
                <div key={label} className="min-w-0">
                  <dt className="text-sm text-slate-400">{label}</dt>
                  <dd className="mt-1 font-semibold tabular-nums text-slate-100">{value}</dd>
                </div>
              ))}
            </dl>
          ) : null}
        </div>
      </div>
    </section>
  );
}
