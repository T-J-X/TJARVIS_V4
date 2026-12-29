"use client";

import { Fragment, useId, useRef, useState, type ReactNode } from "react";
import type { displayStatus } from "@/app/components/module-health-badge";

type Status = ReturnType<typeof displayStatus>;
type Filter = Status | "All";
export interface ListingItem {
  id: string;
  fields: [name: string, summary: string, category: string, classLabel: string];
  status: Status;
  card: ReactNode;
}

const priority: Status[] = ["Attention", "Active", "Disabled", "No status", "Roadmap"];
const filters: Filter[] = ["All", ...priority];
const normalize = (text: string) => text.trim().replace(/\s+/g, " ").toLowerCase();
const layouts = [
  ["grid", "Grid view", "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z"],
  ["list", "List view", "M4 5h1m4 0h11M4 12h1m4 0h11M4 19h1m4 0h11"],
] as const;

export function CatalogueFilters({ items }: { items: ListingItem[] }): JSX.Element {
  const [filter, setFilter] = useState<Filter>("All");
  const [category, setCategory] = useState("");
  const [layout, setLayout] = useState<"grid" | "list">("grid");
  const [query, setQuery] = useState("");
  const search = useRef<HTMLInputElement>(null);
  const descriptionPrefix = useId();
  const text = normalize(query);
  const categories = [...new Set(items.map(({ fields }) => fields[2]))].sort();
  const ordered = [...items].sort((a, b) => priority.indexOf(a.status) - priority.indexOf(b.status));
  const visible = ordered.filter(({ fields, status }) =>
    (filter === "All" || filter === status) && (!category || category === fields[2]) &&
    fields.some((field) => normalize(field).includes(text))
  );

  function clearFilters() {
    setFilter("All");
    setCategory("");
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
        <label className="catalogue-category">
          <span className="sr-only">Module category</span>
          <select value={category} onChange={event => setCategory(event.target.value)}>
            <option value="">All categories</option>
            {categories.map(name => <option key={name} value={name}>{name}</option>)}
          </select>
          <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
            <path d="m6 9 6 6 6-6" />
          </svg>
        </label>
        <div className="catalogue-layout" role="group" aria-label="Module layout">
          {layouts.map(([value, label, path]) => (
            <button
              key={value}
              type="button"
              aria-pressed={layout === value}
              aria-label={label}
              title={label}
              onClick={() => setLayout(value)}
            >
              <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24"><path d={path} /></svg>
            </button>
          ))}
        </div>
      </div>
      <div className="catalogue-status-row">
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
        <div className="catalogue-results">
          <p role="status" aria-atomic="true">{visible.length} of {items.length} modules</p>
          {filter !== "All" || query || category ? (
            <button type="button" onClick={clearFilters}>Clear filters</button>
          ) : null}
        </div>
      </div>
      {visible.length ? (
        <div className="module-grid" data-layout={layout}>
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
