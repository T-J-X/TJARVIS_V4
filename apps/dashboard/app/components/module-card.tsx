import Link from "next/link";
import type { ReactNode } from "react";
import type { ModuleListing } from "@/app/lib/dashboard-data";
import { displayStatus, ModuleHealthBadge } from "@/app/components/module-health-badge";

interface ModuleCardProps {
  module: ModuleListing;
  guildId?: string;
  children?: ReactNode;
}

// These small strokes supplement the visible category label.
const symbols = new Map([
  ["Analytics", "M4 19V12 M10 19V5 M16 19V9 M22 19V3"],
  ["Automation", "M14 2 4 14h7l-1 8 10-12h-7z"],
  ["Community", "M16 20v-2a6 5 0 0 0-12 0v2 M14 7a4 4 0 1 1-8 0 4 4 0 1 1 8 0 M18 4a4 4 0 0 1 0 7 M18 14q4 1 4 6"],
  ["Core", "M12 3 2 8l10 5 10-5z M2 12l10 5 10-5 M2 16l10 5 10-5"],
  ["Economy", "M3 7a9 4 0 1 0 18 0 9 4 0 1 0-18 0 M3 7v10a9 4 0 0 0 18 0V7 M3 12a9 4 0 0 0 18 0"],
  ["Engagement", "M12 2l3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1z"],
  ["Events", "M3 6h18v15H3z M3 10h18 M8 3v5 M16 3v5 M8 15h2 M14 15h2"],
  ["Moderation", "M12 2 3 6v5q0 6 9 11 9-5 9-11V6z M8 12l3 3 5-6"],
  ["Social", "M4 4h16v13H9l-5 4z M8 9h8 M8 13h5"],
  ["Voice", "M9 6a3 3 0 0 1 6 0v5a3 3 0 0 1-6 0z M5 10a7 7 0 0 0 14 0 M12 17v4 M8 21h8"],
]);

export function ModuleCard({ module, guildId, children }: ModuleCardProps): JSX.Element {
  const { status, category, name, featureCount } = module;
  const label = displayStatus(module);
  const roadmap = label === "Roadmap";
  return (
    <article className="module-card" data-state={label}>
      <header className="module-card-header">
        <span className="module-category" data-category={category}>
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24">
            <path d={symbols.get(category) ?? "M4 20V4h15l-3 5 3 5H4"} />
          </svg>
          {roadmap ? "Planned" : category}
        </span>
        {status && !roadmap ? (
          <ModuleHealthBadge {...status} />
        ) : (
          <span className="module-status-badge module-status-neutral">{label}</span>
        )}
      </header>
      <h2>{name}</h2>
      <p className="module-summary">{module.summary}</p>
      {children}
      {!guildId && status && !roadmap ? (
        <p className="module-updated">
          Updated <time dateTime={status.lastUpdated}>{new Date(status.lastUpdated).toLocaleString("en-US", {
            dateStyle: "medium", timeStyle: "short", timeZone: "UTC",
          })} UTC</time>
        </p>
      ) : null}
      <footer>
        <span>{featureCount} {featureCount === 1 ? "feature" : "features"}</span>
        {guildId && !roadmap ? (
          <Link href={`/server/${guildId}/modules/${module.moduleId}`} aria-label={`Inspect ${name}`} prefetch={false}>
            Inspect
            <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
              <path d="M4 12h15m-6-6 6 6-6 6" />
            </svg>
          </Link>
        ) : null}
      </footer>
    </article>
  );
}
