"use client";

import { useRef, useState } from "react";
import type { MeshDestination, MeshSource } from "@/app/lib/translation-mesh-example";
import type { RouteOptions } from "@/app/lib/translation-route-example";
import { meshDisplay, type MeshDisplay } from "@/app/lib/translation-mesh-display";
import { MeshMessage, TranslationModes } from "./translation-route-preview";
import styles from "./translation-mesh.module.css";

const examples = [
  { key: "original", label: "New message" },
  { key: "retry", label: "Retry after one copy" },
  { key: "echo", label: "Translated copy" },
  { key: "noIntent", label: "No message access" },
] as const;

const status = {
  candidate: { label: "Candidate", detail: "The example selects this channel. Sending would still need provider support, permissions and usage checks." },
  recorded: { label: "Already copied", detail: "A copy is recorded for this channel. The retry skips it to avoid a duplicate." },
  missing: { label: "Missing channel", detail: "The saved destination is absent from the channel list. Its language stays visible and no other channel takes its place." },
};

const stops = {
  translated: { title: "Loop prevented", detail: "This message is already a translated copy. It cannot start another translation." },
  unconfirmed: { title: "Message access required", detail: "Without confirmed Message Content Intent, automatic mirroring stops before any message is read." },
};

function Endpoint({ node }: { node: MeshSource | MeshDestination }) {
  return (
    <span className={styles.endpoint}>
      <span className={styles.code} aria-hidden="true">{node.code.toUpperCase()}</span>
      <span>
        <strong>{node.language}</strong>
        {node.channel && <bdi>{node.channel}</bdi>}
      </span>
    </span>
  );
}

// Three fixed rows, with connectors confined to the gutter. The list
// carries the same labels and states in reading order for keyboard and AT.
function ChannelMap({ source, routes }: { source: MeshSource; routes: MeshDestination[] }) {
  return (
    <div className={styles.map} id="mesh-map" aria-hidden="true">
      <div className={styles.origin}>
        <span>Source</span>
        <Endpoint node={source} />
      </div>
      <svg viewBox="0 0 100 300" preserveAspectRatio="none" className={styles.lines}>
        {routes.map((route, index) => {
          const y = index * 100 + 50;
          return (
            <g key={route.code} data-state={route.state}>
              <path d={`M0 150 C56 150 42 ${y} 94 ${y}`} vectorEffect="non-scaling-stroke" />
              <path d={route.state === "missing" ? `M88 ${y - 4}l9 8m0 -8-9 8` : `M88 ${y - 5}l8 5-8 5`}
                vectorEffect="non-scaling-stroke" />
            </g>
          );
        })}
      </svg>
      {routes.map(route => (
        <div key={route.code} className={styles.node} data-state={route.state}>
          <Endpoint node={route} />
          <span className={styles.state}>{status[route.state].label}</span>
        </div>
      ))}
    </div>
  );
}

function RouteCard({ source, route, display }: { source: MeshSource; route: MeshDestination; display?: MeshDisplay }) {
  const sheet = useRef<HTMLDialogElement>(null);
  const [preview, setPreview] = useState(0);
  const title = "route-" + route.code;
  const outcome = status[route.state];
  function open() {
    // A rapid reopen can precede the native close event. Always remount
    // the message editor so it cannot retain a previous alias choice.
    setPreview(previous => previous + 1);
    sheet.current?.showModal();
  }
  return (
    <li data-state={route.state}>
      <button type="button" aria-haspopup="dialog" className={styles.route} onClick={open}>
        <Endpoint node={route} />
        <span className={styles.state}>{outcome.label}</span>
        <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24"><path d="m9 6 6 6-6 6" /></svg>
      </button>
      <dialog ref={sheet} className={styles.sheet} aria-labelledby={title} aria-describedby={title + "-note"}
        onClose={event => { if (!event.currentTarget.open) setPreview(0); }}>
        <header>
          <h3 id={title}>{source.language} to {route.language}</h3>
          <button type="button" aria-label="Close route" onClick={() => sheet.current?.close()}>
            <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24"><path d="m6 6 12 12m0-12L6 18" /></svg>
          </button>
        </header>
        <div className={styles.sheetBody} tabIndex={0} role="region" aria-label="Route details">
          <dl>
            <div><dt>Source</dt><dd><bdi>{source.channel}</bdi></dd></div>
            <div><dt>Destination</dt><dd><bdi>{route.channel ?? "Unresolved"}</bdi></dd></div>
          </dl>
          <strong className={styles.state}>{outcome.label}</strong>
          <p id={title + "-note"}>{outcome.detail}</p>
          {preview > 0 && display && <MeshMessage display={display} key={preview} />}
        </div>
      </dialog>
    </li>
  );
}

function MeshWorkshop({ sources, options }: { sources: MeshSource[]; options?: RouteOptions }) {
  const [index, setIndex] = useState(0);
  const [example, setExample] = useState(0);
  const [expanded, setExpanded] = useState(false);
  const [choosing, setChoosing] = useState(false);
  const source = sources[index];
  const result = source[examples[example].key];
  const routes = typeof result === "string" ? [] : result;
  const blocked = typeof result === "string" ? stops[result] : undefined;
  const count = routes.filter(route => route.state === "candidate").length;
  function reset() {
    setIndex(0);
    setExample(0);
    setExpanded(false);
  }

  return (
    <div className={styles.workshop}>
      <button type="button" className={styles.choose} aria-expanded={choosing} aria-controls="mesh-controls"
        onClick={() => setChoosing(!choosing)}>
        <span>
          <span className="sr-only">Source channel </span>
          <bdi>{source.channel}</bdi> · {source.language}
          <span className={styles.current}>{examples[example].label}</span>
        </span>
        <span>{choosing ? "Done" : "Change"}</span>
      </button>
      <div id="mesh-controls" className={styles.controls} data-open={choosing}>
        <label>
          Source channel
          <select value={index} onChange={e => setIndex(Number(e.target.value))}>
            {sources.map((item, i) => <option key={item.code} value={i}>{item.channel} · {item.language}</option>)}
          </select>
        </label>
        <label>
          Example
          <select value={example} onChange={e => setExample(Number(e.target.value))}>
            {examples.map((item, i) => <option key={item.key} value={i}>{item.label}</option>)}
          </select>
        </label>
        <button type="button" className={styles.reset} onClick={reset}>Reset example</button>
      </div>
      <div className={styles.content} data-expanded={expanded}>
        <section className={styles.list} aria-labelledby="mesh-destinations">
          <div className={styles.summary}>
            <h3 id="mesh-destinations">Destinations</h3>
            <span aria-live="polite" aria-atomic="true">
              <span className="sr-only">{source.language}, {examples[example].label}. {blocked?.title} </span>
              {count} {count === 1 ? "candidate" : "candidates"}
            </span>
          </div>
          {blocked ? (
            <div className={styles.stop}>
              <strong>{blocked.title}</strong>
              <p>{blocked.detail}</p>
            </div>
          ) : (
            <>
              <ul>
                {routes.map(route => (
                  <RouteCard key={source.code + "-" + example + "-" + route.code}
                    source={source} route={route} display={meshDisplay(options, source, routes, route)} />
                ))}
              </ul>
              <button className={styles.toggle} type="button" aria-controls="mesh-map" aria-expanded={expanded}
                onClick={() => setExpanded(!expanded)}>{expanded ? "Hide" : "Show"} channel map</button>
            </>
          )}
        </section>
        {!blocked && <ChannelMap source={source} routes={routes} />}
      </div>
    </div>
  );
}

export function TranslationMeshPreview({ sources, options }: { sources: MeshSource[]; options?: RouteOptions }) {
  function jump() {
    const heading = document.getElementById("routing-title");
    heading?.focus({ preventScroll: true });
    heading?.scrollIntoView({ block: "start" });
  }

  return (
    <section aria-labelledby="mesh-title" className={styles.mesh}>
      <header className={styles.heading}>
        <h2 id="mesh-title">Language mesh</h2>
        <button type="button" className={styles.jump} aria-label="Routing and targets" onClick={jump}>
          <span>Routing<span className={styles.longLabel}> and targets</span></span>
          <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24"><path d="M12 4v16m6-6-6 6-6-6" /></svg>
        </button>
        <p>Sample routes only. Nothing is translated or sent.</p>
      </header>
      <TranslationModes options={options}>
        <MeshWorkshop sources={sources} options={options} />
      </TranslationModes>
    </section>
  );
}
