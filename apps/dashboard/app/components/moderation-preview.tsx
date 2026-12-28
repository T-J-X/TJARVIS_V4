"use client";

import { useState } from "react";

const permissions = ["Missing", "Denied", "Granted"] as const;
const roles = [
  { value: "Unknown", label: "Unknown" },
  { value: "BelowBot", label: "Below bot" },
  { value: "EqualToBot", label: "Equal to bot" },
  { value: "AboveBot", label: "Above bot" },
] as const;

// Illustrate the order of two preflight_ban checks with local examples only.
function explain(permission: (typeof permissions)[number], role: (typeof roles)[number]) {
  if (permission !== "Granted") {
    return {
      title: "Ban permission required",
      detail: "The bot needs ban permission for this member before the role check can run.",
    };
  }
  if (role.value === "Unknown") {
    return {
      title: "Role position unknown",
      detail: "The example can’t tell whether the member’s highest role is below the bot’s.",
    };
  }
  if (role.value !== "BelowBot") {
    return {
      title: "Role must be lower",
      detail: "The member’s highest role must sit strictly below the bot’s highest role.",
    };
  }
  return {
    title: "Both checks pass in this example",
    detail: "The member’s highest role is below the bot’s. This example grants no permission.",
  };
}

export function ModerationPreview(): JSX.Element {
  const [permission, setPermission] = useState<(typeof permissions)[number]>(permissions[0]);
  const [role, setRole] = useState<(typeof roles)[number]>(roles[0]);
  const result = explain(permission, role);

  return (
    <section className="app-card" aria-labelledby="moderation-preview-title">
      <h2 id="moderation-preview-title" className="section-title">Ban check example</h2>
      <p className="section-subtitle">
        Explore a synthetic example. Moderation stays disabled.
        Nothing is saved or sent to Discord.
      </p>
      <div className="-mx-3 mt-4 grid grid-cols-1 items-center gap-4 sm:mx-0 lg:grid-cols-2">
        <div className="flex min-w-0 flex-wrap items-end gap-3 lg:grid lg:grid-cols-1">
          <label className="block min-w-0 flex-1 basis-44 space-y-1 text-sm text-slate-100">
            <span>Ban permission</span>
            <select
              className="t-dashboard-select block min-w-0 text-base"
              value={permission}
              onChange={(event) => {
                const selected = permissions.find((item) => item === event.currentTarget.value);
                if (selected) setPermission(selected);
              }}
            >
              {permissions.map((item) => (
                <option key={item} value={item}>{item}</option>
              ))}
            </select>
          </label>
          <label className="block min-w-0 flex-1 basis-44 space-y-1 text-sm text-slate-100">
            <span>Member’s highest role</span>
            <select
              className="t-dashboard-select block min-w-0 text-base"
              value={role.value}
              onChange={(event) => {
                const selected = roles.find((item) => item.value === event.currentTarget.value);
                if (selected) setRole(selected);
              }}
            >
              {roles.map((item) => (
                <option key={item.value} value={item.value}>{item.label}</option>
              ))}
            </select>
          </label>
        </div>
        <div
          role="status"
          aria-live="polite"
          aria-atomic="true"
          className="min-w-0 rounded-lg border-l-4 border-cyan-300 bg-slate-950/60 px-[10px] py-3 sm:p-4"
        >
          <h3 className="font-semibold text-slate-100">{result.title}</h3>
          <p className="mt-1 text-sm leading-relaxed text-slate-300">{result.detail}</p>
          <dl className="mt-3 space-y-2 border-t border-slate-700 pt-3 text-sm">
            <div className="flex flex-wrap justify-between gap-x-4 gap-y-0.5">
              <dt className="text-slate-400">Ban permission</dt>
              <dd className="font-medium text-slate-100">{permission}</dd>
            </div>
            <div className="flex flex-wrap justify-between gap-x-4 gap-y-0.5">
              <dt className="text-slate-400">Member’s highest role</dt>
              <dd className="font-medium text-slate-100">{role.label}</dd>
            </div>
          </dl>
        </div>
      </div>
    </section>
  );
}
