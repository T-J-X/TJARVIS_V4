import type { DashboardContext } from "@/app/lib/dashboard-data";
import { inspectModuleExample } from "@/app/lib/module-inspection";
import { CatalogueFilters, type ListingItem } from "@/app/components/catalogue-filters";
import { catalogueClassLabel, ModuleCard } from "@/app/components/module-card";
import { ExpandedModuleCard } from "@/app/components/expanded-module-card";
import { displayStatus } from "@/app/components/module-health-badge";

export function ModuleControlCentre({ context }: { context: DashboardContext }): JSX.Element {
  const { guild: { id: guildId }, modules } = context;
  // Keep health records and fixture imports on the server. The client receives
  // only rendered cards and the listing fields needed for local filtering.
  const items = modules.map<ListingItem>((module) => {
    const { moduleId, name, summary, category } = module;
    const { access, configuration } = inspectModuleExample(context, moduleId);
    return {
      id: moduleId,
      fields: [name, summary, category, catalogueClassLabel(module)],
      status: displayStatus(module),
      card: configuration
        ? <ExpandedModuleCard guildId={guildId} module={module} health={configuration.health} />
        : <ModuleCard guildId={guildId} module={module} locked={access === "Locked"} />,
    };
  });

  return <CatalogueFilters key={guildId} items={items} />;
}
