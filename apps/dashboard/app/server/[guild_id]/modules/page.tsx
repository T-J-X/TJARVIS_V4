import { requireGuildContext } from "@/app/lib/server-context";
import { ModuleControlCentre } from "@/app/components/module-control-centre";

export default function ModulesPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = requireGuildContext(params.guild_id);

  return (
    <div className="space-y-4">
      <h1 className="section-title">Modules</h1>
      <p className="section-subtitle">Review available modules for {context.guild.name}.</p>
      <ModuleControlCentre guildId={context.guild.id} modules={context.modules} moduleHealth={context.moduleHealth} expandedModuleId="events" />
    </div>
  );
}
