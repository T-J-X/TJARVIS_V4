"use client";

import { useState } from "react";
import type { TicketExample } from "@/app/lib/ticket-example";

// Synthetic examples only. The selected stage and topic never leave this card.
const stages = [
  {
    value: "panel",
    label: "Support panel",
    title: "Get help",
    detail: "A member could choose a topic from the menu, then use the matching button.",
  },
  {
    value: "form",
    label: "Optional form",
    title: "Request details",
    detail: "An optional form could ask for a short title and more detail before a ticket opens.",
  },
  {
    value: "intro",
    label: "Ticket intro",
    title: "Ticket introduction",
    detail: "An opening card could remind the member which topic they chose and what to include.",
  },
  {
    value: "summary",
    label: "Transcript summary",
    title: "Closed ticket summary",
    detail: "No messages, staff notes or transcript files are shown.",
  },
] as const;

export function TicketPanelPreview({ example }: { example: TicketExample }): JSX.Element {
  const { topics, channelName, format } = example;
  const [stage, setStage] = useState<(typeof stages)[number]>(stages[0]);
  const [topic, setTopic] = useState<(typeof topics)[number]>(topics[0]);

  // These are display labels, never working ticket controls or submitted answers.
  const fields = {
    panel: [["Topic menu", topic.label], ["Button label", topic.button]],
    form: [["Topic", topic.label], ["Short text field", topic.title], ["Paragraph field", topic.details]],
    intro: [["Topic", topic.label], ["Suggested details", topic.guidance]],
    summary: [["Topic", topic.label], ["Example format", format], ["Message count", "Not shown"]],
  }[stage.value];

  return (
    <section className="app-card" aria-labelledby="ticket-panel-preview-title">
      <h2 id="ticket-panel-preview-title" className="section-title">Ticket panel preview</h2>
      <p className="section-subtitle">
        Explore a synthetic example. Nothing is saved or sent to Discord.
      </p>
      <div className="mt-4 grid grid-cols-1 items-center gap-4 lg:grid-cols-2">
        <div className="grid min-w-0 grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-1">
          <label className="block min-w-0 space-y-1 text-sm text-slate-100">
            <span>Example stage</span>
            <select
              className="t-dashboard-select block min-w-0 text-base"
              value={stage.value}
              onChange={(event) => {
                const selected = stages.find((item) => item.value === event.currentTarget.value);
                if (selected) setStage(selected);
              }}
            >
              {stages.map((item) => (
                <option key={item.value} value={item.value}>{item.label}</option>
              ))}
            </select>
          </label>
          <label className="block min-w-0 space-y-1 text-sm text-slate-100">
            <span>Example topic</span>
            <select
              className="t-dashboard-select block min-w-0 text-base"
              value={topic.value}
              onChange={(event) => {
                const selected = topics.find((item) => item.value === event.currentTarget.value);
                if (selected) setTopic(selected);
              }}
            >
              {topics.map((item) => (
                <option key={item.value} value={item.value}>{item.label}</option>
              ))}
            </select>
          </label>
        </div>

        <div
          role="status"
          aria-live="polite"
          aria-atomic="true"
          className="min-w-0 rounded-lg border-l-4 border-cyan-300 bg-slate-950/60 p-4"
        >
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs font-medium">
            <span className="flex items-center gap-2 text-cyan-200">
              <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinejoin="round">
                <path d="M3 5h18v5a2 2 0 0 0 0 4v5H3v-5a2 2 0 0 0 0-4z" />
                <path d="M15 5v14" strokeDasharray="2 2" />
              </svg>
              {stage.label}
            </span>
            <span className="break-words text-slate-300">{channelName}</span>
          </div>
          <h3 className="mt-2 font-semibold text-slate-100">{stage.title}</h3>
          <p className="mt-1 text-sm leading-relaxed text-slate-300">{stage.detail}</p>
          <dl className="mt-3 space-y-2 border-t border-slate-700 pt-3 text-sm">
            {fields.map(([label, value]) => (
              <div key={label} className="flex flex-wrap justify-between gap-x-4 gap-y-0.5">
                <dt className="text-slate-400">{label}</dt>
                <dd className="font-medium text-slate-100">{value}</dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  );
}
