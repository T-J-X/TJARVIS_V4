"use client";

import { useState } from "react";

interface WelcomePreviewProps {
  channelName: string;
  roleName: string;
}

export function WelcomePreview({ channelName, roleName }: WelcomePreviewProps): JSX.Element {
  const [message, setMessage] = useState<"Welcome" | "Goodbye">("Welcome");
  const [firstStep, setFirstStep] = useState(true);
  const welcome = message === "Welcome";

  return (
    <section className="app-card" aria-labelledby="welcome-preview-title">
      <h2 id="welcome-preview-title" className="section-title">Welcome and goodbye preview</h2>
      <p className="section-subtitle">
        Try a synthetic example while the module stays disabled. Nothing is saved or sent to Discord.
      </p>
      <div className="-mx-2 mt-4 grid grid-cols-1 items-start gap-4 sm:mx-0 lg:grid-cols-2">
        <fieldset className="min-w-0">
          <legend className="text-sm font-medium text-slate-300">Example message</legend>
          <div className="mt-2 flex flex-wrap gap-2">
            {(["Welcome", "Goodbye"] as const).map((choice) => (
              <label
                key={choice}
                className={`flex min-h-11 min-w-0 grow basis-28 cursor-pointer flex-wrap items-center justify-center gap-[8px] rounded-lg border px-[10px] py-2 text-sm font-semibold ${
                  message === choice
                    ? "border-cyan-300 bg-cyan-300/10 text-cyan-100"
                    : "border-slate-700 text-slate-200 hover:border-slate-500"
                }`}
              >
                <input
                  type="radio"
                  name="welcome-preview-message"
                  value={choice.toLowerCase()}
                  checked={message === choice}
                  onChange={() => setMessage(choice)}
                  className="h-[20px] w-[20px] shrink-0 cursor-pointer accent-cyan-300"
                />
                <span className="min-w-0">{choice}</span>
              </label>
            ))}
          </div>
          {welcome ? (
            <label className="mt-2 flex min-h-11 cursor-pointer items-center gap-[8px] px-[10px] py-2 text-sm text-slate-200">
              <input
                type="checkbox"
                checked={firstStep}
                onChange={(event) => setFirstStep(event.currentTarget.checked)}
                className="h-[20px] w-[20px] shrink-0 cursor-pointer accent-cyan-300"
              />
              <span className="min-w-0">Include a first step</span>
            </label>
          ) : null}
        </fieldset>

        <div role="status" aria-live="polite" aria-atomic="true" className="min-w-0 text-sm text-slate-300">
          <div className="mb-2 flex flex-wrap items-center justify-between gap-x-3 gap-y-1 font-medium">
            <bdi className="min-w-0 text-slate-100">{channelName}</bdi>
            <span className="text-xs">{welcome ? "Member joins" : "Member leaves"}</span>
          </div>
          <div className={`space-y-1 rounded-lg border-l-4 bg-slate-950/60 px-[10px] py-3 sm:px-4 ${
            welcome ? "border-cyan-300" : "border-violet-300"
          }`}>
            <h3 className="text-base font-semibold text-slate-100">
              {welcome ? "Welcome aboard!" : "Goodbye for now!"}
            </h3>
            <p>{welcome ? "We’re glad you’re here." : "Thanks for being part of our community."}</p>
            {welcome && firstStep ? <p>Say hello and share a favorite hobby.</p> : null}
          </div>
          {welcome ? (
            <div className="mt-3 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
              <span>Example role</span>
              <bdi className="min-w-0 rounded bg-slate-800 px-1.5 py-0.5 font-medium text-slate-100">{roleName}</bdi>
              <span>No role assigned.</span>
            </div>
          ) : null}
        </div>
      </div>
    </section>
  );
}
