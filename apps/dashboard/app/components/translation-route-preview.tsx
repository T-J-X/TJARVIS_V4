"use client";

import { useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { RouteChannel, RouteOptions } from "@/app/lib/translation-route-example";
import type { MeshDisplay } from "@/app/lib/translation-mesh-display";
import styles from "./translation-route.module.css";

type Mode = "network" | "single";
type Format = "embedded" | "native";
type Choice = { format: Format; alias: string };
type Draft = Choice & { source: string; target: string; edited: boolean };

const original: Draft = { source: "en", target: "de", format: "embedded", alias: "", edited: false };

// Handwritten examples only. Nothing here is a provider response.
const phrases: Record<string, string> = {
  en: "Meet at the fountain at noon.",
  fr: "Rendez-vous à la fontaine à midi.",
  de: "Wir treffen uns um zwölf am Brunnen.",
};

function DisplayControls({ group, draft, target, edit }: {
  group: string;
  draft: Choice;
  target: RouteChannel;
  edit: (choice: Partial<Choice>) => void;
}) {
  return (
    <>
      <fieldset>
        <legend>{group === "return-format" ? "Return display mode" : "Display mode"}</legend>
        <div className={styles.format}>
          {(["embedded", "native"] as const).map(format => (
            <label key={format}>
              <input type="radio" name={group} value={format} checked={draft.format === format}
                onChange={() => edit({ format })} />
              {format === "native" ? "Webhook-native" : "Embedded"}
            </label>
          ))}
        </div>
      </fieldset>
      {draft.format === "native" && (
        <div className={styles.alias}>
          <label>
            {group === "return-format" ? "Return alias" : "Route alias"}
            <select value={draft.alias} disabled={!target.alias} onChange={e => edit({ alias: e.target.value })}>
              <option value="">{target.alias ? "Choose an alias" : "No matching alias"}</option>
              {target.alias && <option value={target.alias}>{target.alias}</option>}
            </select>
          </label>
          {target.alias && draft.alias === target.alias && (
            <span aria-hidden="true">Selected <bdi>{target.alias}</bdi></span>
          )}
        </div>
      )}
    </>
  );
}

function MessageExample({ source, target, draft, status, mesh = false }: {
  source: RouteChannel;
  target: RouteChannel;
  draft: Choice;
  mesh?: boolean;
  status: RouteOptions["directions"][number]["status"];
}) {
  const native = draft.format === "native";
  const listed = status !== "unlisted";
  const recorded = status === "recorded" && !mesh && !native;
  const missing = native && (!target.alias || draft.alias !== target.alias);
  return (
    <div className={styles.preview}>
      <header>
        {mesh ? <h4>Message preview</h4> : <h3>Message preview</h3>}
        <span>Written example</span>
      </header>
      <div aria-live="polite" aria-atomic="true" className={styles.flow}>
        <div>
          <div className={styles.channel}><bdi>{source.channel}</bdi> · {source.language}</div>
          <p lang={source.code}>{phrases[source.code]}</p>
        </div>
        <div>
          <div className={styles.channel}><bdi>{target.channel}</bdi> · {target.language}</div>
          {!listed ? (
            <p className={styles.blocked}>This direction is absent from the sample language list.</p>
          ) : missing ? (
            <p className={styles.blocked}>{target.alias ? "Choose an alias for this destination." :
              "No matching translation alias. Choose another channel or switch to Embedded."}</p>
          ) : (
            <div className={styles.message} data-format={draft.format}>
              <strong>{native ? "Example member" : "TJARVIS · Translation"}</strong>
              {!native && <span>From Example member in <bdi>{source.channel}</bdi></span>}
              <p lang={target.code}>{phrases[target.code]}</p>
            </div>
          )}
          <div className={styles.checks}>
            <span data-listed={listed}>{listed ? "Direction listed" : "Direction not listed"}</span>
            {listed && <span>{recorded ? "Original sample test passed" : "No test for these settings"}</span>}
          </div>
        </div>
      </div>
    </div>
  );
}

export function MeshMessage({ display }: { display: MeshDisplay }) {
  const [choice, setChoice] = useState<Choice>({ format: "embedded", alias: "" });
  const { source, target, listed } = display;
  return (
    <div className={styles.candidate}>
      {listed && (
        <div className={styles.editor}>
          <DisplayControls group={"mesh-" + target.code} target={target} draft={choice}
            edit={change => setChoice({ ...choice, alias: "", ...change })} />
        </div>
      )}
      <MessageExample source={source} target={target} draft={choice} status={listed ? "listed" : "unlisted"} mesh />
    </div>
  );
}

type ReturnProps = {
  options: RouteOptions;
  source: RouteChannel;
  target: RouteChannel;
  format: Format;
  draft: Choice | null;
  change: (next: Choice | null) => void;
};

function ReturnRoute({ options, source, target, format, draft, change }: ReturnProps) {
  const back = options.directions.find(item => item.source === target.code && item.target === source.code);
  if (!back) return <p>Return route unavailable.</p>;
  const listed = back.status !== "unlisted";
  return (
    <div className={styles.returnRoute}>
      <button type="button" aria-controls="return-route" aria-expanded={draft !== null}
        onClick={() => change(draft ? null : { format, alias: "" })}>
        <span>{draft ? "Hide return route" : "Compare return route"}</span>
        <span>{target.language} → {source.language}</span>
        <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24"><path d="m6 9 6 6 6-6" /></svg>
      </button>
      <section aria-label="Return route" id="return-route" hidden={!draft}>
        {draft && (
          <div className={styles.single}>
            <div className={styles.editor}>
              <div>
                <h3>Return direction</h3>
                <p><bdi>{target.channel}</bdi> → <bdi>{source.channel}</bdi></p>
              </div>
              {listed ? (
                <DisplayControls group="return-format" draft={draft} target={source}
                  edit={next => change({ ...draft, alias: "", ...next })} />
              ) : (
                <p>Try a different language pair above to compare both messages.</p>
              )}
            </div>
            <MessageExample source={target} target={source} draft={draft}
              status={listed ? "listed" : "unlisted"} />
          </div>
        )}
      </section>
    </div>
  );
}

function SingleRoute({ options }: { options: RouteOptions }) {
  const [draft, setDraft] = useState<Draft>(original);
  const [back, setBack] = useState<Choice | null>(null);
  const source = options.channels.find(item => item.code === draft.source);
  const target = options.channels.find(item => item.code === draft.target);
  const direction = options.directions.find(item => item.source === draft.source && item.target === draft.target);
  if (!source || !target || !direction) return <p>Route preview unavailable.</p>;

  // Even an edit followed by a reversal invalidates the last test.
  // An alias never follows a change in direction or destination.
  function edit(change: Partial<Pick<Draft, "source" | "target" | "format" | "alias">>) {
    if ("source" in change || "target" in change) setBack(null);
    setDraft({ ...draft, alias: "", ...change, edited: true });
  }
  function channels(except: string) {
    return options.channels.filter(item => item.code !== except).map(item => (
      <option value={item.code} key={item.code}>{item.channel} · {item.language}</option>
    ));
  }
  return (
    <>
      <div className={styles.single}>
        <div className={styles.editor}>
          <header>
            <h3>Direction</h3>
            <button type="button" onClick={() => { setBack(null); setDraft(original); }}>Reset route</button>
          </header>
          <div className={styles.path}>
            <label>
              From
              <select value={source.code} onChange={e => edit({ source: e.target.value })}>
                {channels(target.code)}
              </select>
            </label>
            <button type="button" aria-label="Reverse direction" onClick={() => edit({ source: target.code, target: source.code })}>
              <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24"><path d="M4 7h16l-4-4m4 14H4l4 4" /></svg>
            </button>
            <label>
              To
              <select value={target.code} onChange={e => edit({ target: e.target.value })}>
                {channels(source.code)}
              </select>
            </label>
          </div>
          <DisplayControls group="route-format" draft={draft} target={target} edit={edit} />
        </div>
        <MessageExample source={source} target={target} draft={draft}
          status={draft.edited && direction.status === "recorded" ? "listed" : direction.status} />
      </div>
      <ReturnRoute options={options} source={source} target={target} format={draft.format} draft={back}
        change={next => {
          setDraft({ ...draft, edited: true });
          setBack(next);
        }} />
    </>
  );
}

const modes: Mode[] = ["network", "single"];

export function TranslationModes({ options, children }: { options?: RouteOptions; children: ReactNode }) {
  const list = useRef<HTMLDivElement>(null);
  const [mode, setMode] = useState<Mode>("network");
  if (!options) return children;

  function move(event: KeyboardEvent<HTMLButtonElement>) {
    let next: Mode;
    switch (event.key) {
      case "Home": next = "network"; break;
      case "End": next = "single"; break;
      case "ArrowLeft":
      case "ArrowRight": next = mode === "single" ? "network" : "single"; break;
      default: return;
    }
    event.preventDefault();
    setMode(next);
    list.current?.querySelector<HTMLButtonElement>("#" + next + "-tab")?.focus();
  }

  // Switching views preserves local drafts. A guild change remounts the
  // entire preview. Neither view can enable the module or send a message.
  return (
    <>
      <div role="tablist" aria-label="Translation mode" ref={list} className={styles.tabs}>
        {modes.map(item => (
          <button type="button" role="tab" id={item + "-tab"} key={item}
            aria-controls={item + "-panel"} tabIndex={mode === item ? 0 : -1} aria-selected={mode === item}
            onClick={() => setMode(item)} onKeyDown={move}>
            {item === "network" ? "Mesh network" : "Single route"}
          </button>
        ))}
      </div>
      <div role="tabpanel" aria-labelledby="network-tab" id="network-panel" hidden={mode !== "network"}>
        {children}
      </div>
      <div role="tabpanel" aria-labelledby="single-tab" id="single-panel" hidden={mode !== "single"}>
        <SingleRoute options={options} />
      </div>
    </>
  );
}
