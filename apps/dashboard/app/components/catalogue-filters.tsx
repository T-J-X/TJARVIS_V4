"use client";

import { Fragment, useId, useRef, useState, type ReactNode } from "react";
import type { displayStatus } from "@/app/components/module-health-badge";

type Status = ReturnType<typeof displayStatus>;
type Filter = Status | "All";
export interface ListingItem {
  id: string;
  fields: string[];
  status: Status;
  card: ReactNode;
}

const priority: Status[] = ["Attention", "Active", "Disabled", "No status", "Roadmap"];
const normalize = (text: string) => text.trim().replace(/\s+/g, " ").toLowerCase();

export function CatalogueFilters({ items }: { items: ListingItem[] }): JSX.Element {
  const [filter, setFilter] = useState<Filter>("All");
  const [query, setQuery] = useState("");
  const search = useRef<HTMLInputElement>(null);
  const descriptionPrefix = useId();
  const text = normalize(query);
  const ordered = [...items].sort((a, b) => priority.indexOf(a.status) - priority.indexOf(b.status));
  const visible = ordered.filter(({ fields, status }) =>
    (filter === "All" || filter === status) && fields.some((field) => normalize(field).includes(text))
  );
  const filters: Filter[] = ["All", ...priority];

  function clearFilters() {
    setFilter("All");
    setQuery("");
    search.current?.focus();
  }

  return (
    <section className="catalogue-browser" aria-label="Module catalogue">
      <div className="catalogue-tools">
        <label className="catalogue-search">
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24">
            <circle cx="10" cy="10" r="7" />
            <path d="m15 15 6 6" />
          </svg>
          <span className="sr-only">Search modules</span>
          <input
            ref={search}
            type="search"
            autoComplete="off"
            spellCheck={false}
            placeholder="Search modules"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
        <div className="catalogue-options" role="group" aria-label="Filter by status">
          {filters.map((label, index) => {
            const count = label === "All" ? items.length : items.filter((item) => item.status === label).length;
            if (label !== "All" && !count) return null;
            const countId = `${descriptionPrefix}-count-${index}`;
            return (
              <button
                key={label}
                type="button"
                aria-label={label}
                aria-describedby={countId}
                aria-pressed={filter === label}
                onClick={() => setFilter(label)}
              >
                {label}{" "}
                <span id={countId}>
                  {count}<span className="sr-only">{count === 1 ? " module" : " modules"}</span>
                </span>
              </button>
            );
          })}
        </div>
      </div>
      <div className="catalogue-results">
        <p role="status" aria-atomic="true">{visible.length} of {items.length} modules</p>
        {filter !== "All" || query ? (
          <button type="button" onClick={clearFilters}>Clear filters</button>
        ) : null}
      </div>
      {visible.length ? (
        <div className="module-grid">
          {visible.map(({ id, card }) => <Fragment key={id}>{card}</Fragment>)}
        </div>
      ) : (
        <div className="app-card app-empty-state">
          <h2>No matching modules</h2>
          <p>Try another search or clear your filters.</p>
        </div>
      )}
    </section>
  );
}
