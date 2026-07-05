import type { ModuleManifest, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface ExpandedModuleCardProps {
  module: ModuleManifest;
  health: ModuleHealth;
  onSelect?: () => void;
}

export function ExpandedModuleCard({
  module,
  health,
  onSelect,
}: ExpandedModuleCardProps): JSX.Element {
  return (
    <article className="module-card module-card-expanded">
      <header className="module-card-header">
        <div>
          <h3 className="font-semibold">{module.name}</h3>
          <p className="text-xs text-slate-300">{module.summary}</p>
        </div>
        <ModuleHealthBadge state={module.state} healthState={module.healthState} hasWarnings={module.hasWarnings} />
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
        <button
          type="button"
          onClick={() => {
            onSelect?.();
          }}
          className="inline-flex rounded bg-cyan-500 px-3 py-1 text-xs font-semibold text-slate-950"
        >
          Open Config
        </button>
        <p className="text-xs text-slate-300">Module ID: {module.moduleId}</p>
      </footer>
    </article>
  );
}
