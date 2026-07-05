import { getGuildContext } from "@/app/lib/dashboard-data";
import { ModuleControlCentre } from "@/app/components/module-control-centre";

export default function ModulesPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = getGuildContext(params.guild_id);

  return (
    <div className="space-y-4">
      <h1 className="section-title">Modules</h1>
      <p className="section-subtitle">Static module catalog and config placeholders for dashboard foundation.</p>
      <ModuleControlCentre modules={context.modules} moduleHealth={context.moduleHealth} expandedModuleId="events" />
    </div>
  );
}
