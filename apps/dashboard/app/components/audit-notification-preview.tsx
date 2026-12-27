"use client";

import { useState } from "react";

// Contract 21 event names. Severity is illustrative for each example.
const examples = [
  { name: "config.published", label: "Configuration published", severity: "Info" },
  { name: "permission.missing", label: "Permission missing", severity: "Warning" },
  { name: "ticket.closed", label: "Ticket closed", severity: "Info" },
] as const;

type Example = (typeof examples)[number];

export function AuditNotificationPreview(): JSX.Element {
  const [example, setExample] = useState<Example>(examples[0]);
  const warning = example.severity === "Warning";

  return (
    <section className="app-card" aria-labelledby="audit-preview-title">
      <h2 id="audit-preview-title" className="section-title">Staff notification preview</h2>
      <p className="section-subtitle">
        Choose a synthetic event to preview its metadata. Nothing is saved or sent to Discord.
      </p>
      <div className="mt-4 grid items-center gap-4 lg:grid-cols-2">
        <label className="block min-w-0 space-y-1 text-sm text-slate-100">
          <span>Example event</span>
          <select
            className="t-dashboard-select block min-w-0 text-base focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-cyan-300"
            value={example.name}
            onChange={(event) => {
              const selected = examples.find((item) => item.name === event.currentTarget.value);
              if (selected) setExample(selected);
            }}
          >
            {examples.map((item) => (
              <option key={item.name} value={item.name}>{item.label}</option>
            ))}
          </select>
        </label>

        <div
          role="status"
          aria-live="polite"
          aria-atomic="true"
          className={`min-w-0 rounded-lg border-l-4 bg-slate-950/60 p-3 ${warning ? "border-amber-300" : "border-cyan-300"}`}
        >
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs font-medium">
            <span className="text-slate-300">Example notification</span>
            <span className={warning ? "text-amber-200" : "text-cyan-200"}>
              <span className="sr-only">Severity </span>{example.severity}
            </span>
          </div>
          <h3 className="mt-2 font-semibold text-slate-100">{example.label}</h3>
          <code className="text-sm text-slate-300">{example.name}</code>
        </div>
      </div>
    </section>
  );
}
