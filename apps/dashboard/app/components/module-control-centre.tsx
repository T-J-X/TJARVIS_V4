import type { ModuleManifest, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleCard } from "@/app/components/module-card";
import { ExpandedModuleCard } from "@/app/components/expanded-module-card";

type ModuleSelection = (moduleId: string) => void;

interface ModuleControlCentreProps {
  modules: ModuleManifest[];
  moduleHealth: Record<string, ModuleHealth>;
  onPickModule?: ModuleSelection;
  expandedModuleId?: string;
}

export function ModuleControlCentre({
  modules,
  moduleHealth,
  onPickModule,
  expandedModuleId,
}: ModuleControlCentreProps): JSX.Element {
  return (
    <section className="app-card">
      <h2 className="section-title">Module Control Centre</h2>
      <p className="section-subtitle">Static scaffold for module toggles and publish status.</p>
      <div className="module-grid mt-4">
        {modules.map((module) => {
          const health = moduleHealth[module.moduleId];
          if (!health) {
            return (
              <ModuleCard
                key={module.moduleId}
                module={module}
                onSelect={() => onPickModule?.(module.moduleId)}
              />
            );
          }

          if (expandedModuleId === module.moduleId) {
            return (
              <ExpandedModuleCard
                key={module.moduleId}
                module={module}
                health={health}
                onSelect={() => onPickModule?.(module.moduleId)}
              />
            );
          }

          return (
            <ModuleCard
              key={module.moduleId}
              module={module}
              health={health}
              onSelect={() => onPickModule?.(module.moduleId)}
            />
          );
        })}
      </div>
    </section>
  );
}
