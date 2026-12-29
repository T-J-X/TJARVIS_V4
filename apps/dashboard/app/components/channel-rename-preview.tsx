"use client";

import { useState } from "react";
import type { ChannelRenameExample } from "@/app/lib/channel-rename-example";
import styles from "./channel-rename-preview.module.css";

export function ChannelRenamePreview({ example }: { example: ChannelRenameExample }): JSX.Element {
  const [index, setIndex] = useState(0);
  const selected = example.views[index];

  return (
    <section className={`app-card ${styles.panel}`} aria-labelledby="channel-preview-title">
      <div className={styles.toolbar}>
        <h2 id="channel-preview-title" className="section-title">Channel name preview</h2>
        <span>Example only</span>
      </div>
      <p className="section-subtitle">Compare four sample checks. The module stays disabled and no channel is renamed.</p>

      <div className={styles.grid}>
        <fieldset>
          <legend>Choose a scenario</legend>
          <div className={styles.choices}>
            {example.views.map(({ label }, i) => (
              <label key={label}>
                <input
                  type="radio"
                  name="channel-preview"
                  value={label}
                  checked={index === i}
                  onChange={() => setIndex(i)}
                />
                {label}
              </label>
            ))}
          </div>
        </fieldset>
        <div className={styles.result} role="status" aria-atomic="true">
          <dl className={styles.names}>
            <div><dt>Current name</dt><dd><bdi>{example.current}</bdi></dd></div>
            <div><dt>Proposed name</dt><dd><bdi>{selected.proposed}</bdi></dd></div>
          </dl>
          <dl className={styles.checks}>
            <div><dt>Minimum interval</dt><dd>{selected.interval}</dd></div>
            <div><dt>Time left</dt><dd>{selected.remaining}</dd></div>
            <div><dt>Rate clearance</dt><dd>{selected.clearance}</dd></div>
          </dl>
          <p>{selected.note}</p>
        </div>
      </div>
    </section>
  );
}
