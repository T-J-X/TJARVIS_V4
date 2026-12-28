import Link from "next/link";
import { notFound } from "next/navigation";
import { requireGuildContext } from "@/app/lib/server-context";
import { ModuleCard } from "@/app/components/module-card";
import { ChannelSelect } from "@/app/components/channel-select";
import { RoleSelect } from "@/app/components/role-select";
import { WebhookAliasSelect } from "@/app/components/webhook-alias-select";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";
import { EmptyState } from "@/app/components/empty-state";
import { AuditNotificationPreview } from "@/app/components/audit-notification-preview";
import { TicketPanelPreview } from "@/app/components/ticket-panel-preview";
import { ticketExample } from "@/app/lib/ticket-example";
import { VerificationPreview } from "@/app/components/verification-preview";
import { verificationExample } from "@/app/lib/verification-example";

export default function ModuleDetailPage({
  params,
}: {
  params: { guild_id: string; module_id: string };
}): JSX.Element {
  const context = requireGuildContext(params.guild_id);
  const moduleData = context.modules.find((item) => item.moduleId === params.module_id);
  if (!moduleData) notFound();

  const { moduleId, name, launchStatus } = moduleData;
  const { objects, guild } = context;
  const health = context.moduleHealth[moduleId];
  const features = context.moduleFeatures[moduleId] ?? [];
  const roadmap = launchStatus === "Roadmap";
  const ticket = ticketExample(context, moduleId);
  const verification = verificationExample(context, moduleId);

  return (
    <div className="space-y-4">
      <h1 className="section-title">{name} module</h1>
      <ModuleCard module={moduleData} />
      {roadmap || !objects || health?.moduleId !== moduleId ? (
        <EmptyState
          title={roadmap ? "On the roadmap" : "Configuration unavailable"}
          detail={roadmap ? "This module is not available at launch." : "There is no configuration preview for this server and module."}
        />
      ) : (
        <>
          <section className="app-card">
            <h2 className="section-title">Feature preview</h2>
            <ul className="mt-3 list-disc pl-5 text-sm text-slate-100">
              {features.map((feature) => (
                <li key={feature.id}>{feature.label} · {feature.enabled ? "On" : "Off"}</li>
              ))}
            </ul>
          </section>
          <section className="app-card space-y-3">
            <h2 className="section-title">Routing and targets</h2>
            <RoleSelect options={objects.roles} />
            <ChannelSelect options={objects.channels} />
            <WebhookAliasSelect aliases={objects.webhookAliases} moduleId={moduleId} />
          </section>
          <PermissionHealthPanel checks={health.checks} moduleName={name} />
        </>
      )}
      {moduleId === "activity-and-audit-logging" && launchStatus === "Launch" && objects && moduleData.status ? (
        <AuditNotificationPreview />
      ) : null}
      {ticket ? <TicketPanelPreview key={guild.id} example={ticket} /> : null}
      {verification ? <VerificationPreview key={guild.id} {...verification} /> : null}
      <Link href={`/server/${guild.id}/modules`} className="inline-flex min-h-11 items-center text-sm text-cyan-200 underline">
        Back to modules
      </Link>
    </div>
  );
}
