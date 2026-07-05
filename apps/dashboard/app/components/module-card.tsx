import type { ModuleManifest, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface ModuleCardProps {
  module: ModuleManifest;
  health?: ModuleHealth;
  onSelect?: () => void;
}

export function ModuleCard({ module, health, onSelect }: ModuleCardProps): JSX.Element {
  return (
    <article className="module-card">
      <header className="module-card-header">
        <div>
          <h3 className="font-semibold">{module.name}</h3>
          <p className="text-xs text-slate-300">{module.summary}</p>
        </div>
        <ModuleHealthBadge state={module.state} healthState={module.healthState} hasWarnings={module.hasWarnings} />
      </header>

      <p className="text-xs text-slate-200">
        Updated: {new Date(module.lastUpdated).toLocaleString("en-US", { dateStyle: "medium", timeStyle: "short" })}
      </p>

      <footer className="mt-4 flex items-center justify-between">
        <span className="text-xs text-slate-300">Features: {module.featureCount}</span>
        <button
          type="button"
          onClick={() => {
            onSelect?.();
          }}
          className="inline-flex rounded bg-cyan-500 px-3 py-1 text-xs font-semibold text-slate-950"
        >
          Inspect
        </button>
      </footer>
      {health ? <p className="mt-3 text-sm">{health.summary}</p> : null}
    </article>
  );
}
