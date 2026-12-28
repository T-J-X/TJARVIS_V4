import { requireGuildContext } from "@/app/lib/server-context";
import { ModuleControlCentre } from "@/app/components/module-control-centre";

export default function ModulesPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = requireGuildContext(params.guild_id);

  return (
    <div className="catalogue">
      <header className="catalogue-hero">
        <p>Server modules</p>
        <h1>Module Control Centre</h1>
        <span>{context.modules.some((module) => module.status)
          ? "See what’s active and what needs setup."
          : "Setup details are unavailable for this server."}</span>
      </header>
      <ModuleControlCentre guildId={context.guild.id} modules={context.modules} moduleHealth={context.moduleHealth} />
    </div>
  );
}
