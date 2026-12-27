import Link from "next/link";
import type { ModuleListing, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface ExpandedModuleCardProps {
  module: ModuleListing;
  health: ModuleHealth;
  guildId: string;
  status: NonNullable<ModuleListing["status"]>;
}

export function ExpandedModuleCard({
  module,
  health,
  guildId,
  status,
}: ExpandedModuleCardProps): JSX.Element {
  return (
    <article className="module-card module-card-expanded">
      <header className="module-card-header">
        <div>
          <h3 className="font-semibold">{module.name}</h3>
          <p className="text-xs text-slate-300">{module.summary}</p>
        </div>
        <ModuleHealthBadge state={status.state} healthState={status.healthState} hasWarnings={status.hasWarnings} />
      </header>

      <p className="mt-3 text-sm">{health.details}</p>
      <ul className="mt-3 list-disc pl-5 text-sm text-slate-200">
        {health.checks.map((check) => (
          <li key={`${health.moduleId}-${check.capability}`}>
            <span className="text-slate-100">{check.capability}</span> · {check.message}
          </li>
        ))}
      </ul>

      <footer className="mt-4 flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs text-slate-300">{module.featureCount} features</span>
        <Link
          href={`/server/${guildId}/modules/${module.moduleId}`}
          aria-label={`Inspect ${module.name}`}
          className="inline-flex min-h-11 items-center rounded bg-cyan-400 px-3 text-sm font-semibold text-slate-950"
        >
          Inspect
        </Link>
      </footer>
    </article>
  );
}
