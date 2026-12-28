"use client";

import { useState } from "react";

// The five gate_mode values in the verification schema. Only the example
// changes when a method is selected.
const methods = [
  { value: "button", label: "Button", detail: "A welcome message includes a single button." },
  { value: "reaction", label: "Reaction", detail: "The welcome message invites a reaction." },
  { value: "captcha", label: "CAPTCHA", detail: "The gate includes a visual check." },
  { value: "question", label: "Question and answer", detail: "The gate presents a custom question." },
  { value: "multi_step", label: "Multi-step", detail: "The gate combines several methods in sequence." },
] as const;

interface VerificationPreviewProps {
  roleName: string;
  channelName: string;
}

export function VerificationPreview({ roleName, channelName }: VerificationPreviewProps): JSX.Element {
  const [gate, setGate] = useState(false);
  const [antiRaid, setAntiRaid] = useState(false);
  const [method, setMethod] = useState<(typeof methods)[number]>(methods[0]);
  const summary = gate
    ? (antiRaid ? "Verification and Anti-Raid" : "Verification only")
    : (antiRaid ? "Anti-Raid only" : "No sections selected");

  return (
    <section className="app-card" aria-labelledby="verification-preview-title">
      <h2 id="verification-preview-title" className="section-title">Verification and Anti-Raid preview</h2>
      <p className="section-subtitle">
        Try either section or both in this synthetic example. Your configuration stays unchanged.
        Nothing is saved or sent to Discord.
      </p>
      <div className="mt-4 grid grid-cols-1 items-start gap-4 lg:grid-cols-2">
        <div className="min-w-0 space-y-3">
          <div className="rounded-lg border border-slate-700 px-3 pb-3">
            <label className="flex min-h-11 cursor-pointer items-center gap-3 text-sm font-semibold text-slate-100">
              <input
                type="checkbox"
                className="h-5 w-5 shrink-0 cursor-pointer accent-cyan-300"
                checked={gate}
                onChange={(event) => setGate(event.currentTarget.checked)}
              />
              Verification gate
            </label>
            <label className="block min-w-0 space-y-1 text-sm text-slate-300">
              <span>Verification method</span>
              <select
                className="t-dashboard-select block min-w-0 text-base disabled:cursor-not-allowed disabled:text-slate-400"
                disabled={!gate}
                value={method.value}
                onChange={(event) => {
                  const selected = methods.find((item) => item.value === event.currentTarget.value);
                  if (selected) setMethod(selected);
                }}
              >
                {methods.map((item) => (
                  <option key={item.value} value={item.value}>{item.label}</option>
                ))}
              </select>
            </label>
          </div>
          <label className="flex min-h-11 cursor-pointer items-center gap-3 rounded-lg border border-slate-700 px-3 text-sm font-semibold text-slate-100">
            <input
              type="checkbox"
              className="h-5 w-5 shrink-0 cursor-pointer accent-cyan-300"
              checked={antiRaid}
              onChange={(event) => setAntiRaid(event.currentTarget.checked)}
            />
            Anti-Raid
          </label>
        </div>

        <div
          role="status"
          aria-live="polite"
          aria-atomic="true"
          className="min-w-0 space-y-3 rounded-lg border-l-4 border-cyan-300 bg-slate-950/60 p-4 text-sm text-slate-300"
        >
          <h3 className="flex items-center gap-2 text-base font-semibold text-slate-100">
            <svg aria-hidden="true" className="shrink-0 text-cyan-200" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinejoin="round">
              <path d="M12 3 4 6v5c0 5 4 8 8 10 4-2 8-5 8-10V6z" />
            </svg>
            {summary}
          </h3>
          {!gate && !antiRaid ? <p>Select a section to see a welcome gate or a moderator alert.</p> : null}
          {gate ? (
            <div className="space-y-1">
              <p className="font-medium text-cyan-200">{method.label} · <bdi>{channelName}</bdi></p>
              <p>{method.detail}</p>
              <p>Example role <bdi className="rounded bg-slate-800 px-1.5 py-0.5 text-slate-100">{roleName}</bdi></p>
            </div>
          ) : null}
          {antiRaid ? (
            <div className="space-y-1 border-t border-slate-700 pt-3">
              <p className="font-medium text-amber-200">Example moderator alert</p>
              <p>Several people joined in quick succession.</p>
            </div>
          ) : null}
        </div>
      </div>
    </section>
  );
}
