import Link from "next/link";
import type { ModuleListing, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface ModuleCardProps {
  module: ModuleListing;
  health?: ModuleHealth;
  guildId?: string;
}

export function ModuleCard({ module, health, guildId }: ModuleCardProps): JSX.Element {
  const { status } = module;
  const roadmap = module.launchStatus === "Roadmap";
  return (
    <article className="module-card">
      <header className="module-card-header">
        <div>
          <h3 className="font-semibold">{module.name}</h3>
          <p className="text-xs text-slate-300">{module.summary}</p>
        </div>
        {roadmap ? (
          <span className="module-status-badge module-status-warning">Roadmap</span>
        ) : status ? (
          <ModuleHealthBadge state={status.state} healthState={status.healthState} hasWarnings={status.hasWarnings} />
        ) : (
          <span className="module-status-badge text-slate-300">No status</span>
        )}
      </header>

      {status && !roadmap ? (
        <p className="text-xs text-slate-200">
          Updated {new Date(status.lastUpdated).toLocaleString("en-US", {
            dateStyle: "medium", timeStyle: "short", timeZone: "UTC",
          })} UTC
        </p>
      ) : null}
      {health && !roadmap ? <p className="mt-3 text-sm">{health.summary}</p> : null}
      <footer className="mt-4 flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs text-slate-300">{module.featureCount} features</span>
        {guildId && !roadmap ? (
          <Link
            href={`/server/${guildId}/modules/${module.moduleId}`}
            aria-label={`Inspect ${module.name}`}
            className="inline-flex min-h-11 items-center rounded bg-cyan-400 px-3 text-sm font-semibold text-slate-950"
          >
            Inspect
          </Link>
        ) : null}
      </footer>
    </article>
  );
}
