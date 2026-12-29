import type { ModuleListing, ModuleHealth } from "@/app/lib/dashboard-data";
import { CatalogueFilters, type ListingItem } from "@/app/components/catalogue-filters";
import { catalogueClassLabel, ModuleCard } from "@/app/components/module-card";
import { ExpandedModuleCard } from "@/app/components/expanded-module-card";
import { displayStatus } from "@/app/components/module-health-badge";

interface ModuleControlCentreProps {
  guildId: string;
  modules: ModuleListing[];
  moduleHealth: Record<string, ModuleHealth>;
}

export function ModuleControlCentre({ guildId, modules, moduleHealth }: ModuleControlCentreProps): JSX.Element {
  // Keep health records and fixture imports on the server. The client receives
  // only rendered cards and the listing fields needed for local filtering.
  const items = modules.map<ListingItem>((module) => {
    const { moduleId, name, summary, category } = module;
    const health = moduleHealth[moduleId];
    const canInspect = module.launchStatus === "Launch" && module.status && health?.moduleId === moduleId;
    return {
      id: moduleId,
      fields: [name, summary, category, catalogueClassLabel(module)],
      status: displayStatus(module),
      card: canInspect
        ? <ExpandedModuleCard guildId={guildId} module={module} health={health} />
        : <ModuleCard guildId={guildId} module={module} />,
    };
  });

  return <CatalogueFilters key={guildId} items={items} />;
}
