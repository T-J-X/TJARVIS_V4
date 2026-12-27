import type { ModuleListing, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleCard } from "@/app/components/module-card";
import { ExpandedModuleCard } from "@/app/components/expanded-module-card";

interface ModuleControlCentreProps {
  guildId: string;
  modules: ModuleListing[];
  moduleHealth: Record<string, ModuleHealth>;
  expandedModuleId?: string;
}

export function ModuleControlCentre({
  guildId,
  modules,
  moduleHealth,
  expandedModuleId,
}: ModuleControlCentreProps): JSX.Element {
  return (
    <section className="app-card">
      <h2 className="section-title">Module Control Centre</h2>
      <p className="section-subtitle">Inspect the catalogue and available setup previews.</p>
      <div className="module-grid mt-4">
        {modules.map((module) => {
          const candidate = moduleHealth[module.moduleId];
          const health = candidate?.moduleId === module.moduleId ? candidate : undefined;
          const props = { guildId, module };
          return health && module.status && module.launchStatus === "Launch" && expandedModuleId === module.moduleId ? (
            <ExpandedModuleCard key={module.moduleId} {...props} status={module.status} health={health} />
          ) : (
            <ModuleCard key={module.moduleId} {...props} health={health} />
          );
        })}
      </div>
    </section>
  );
}
