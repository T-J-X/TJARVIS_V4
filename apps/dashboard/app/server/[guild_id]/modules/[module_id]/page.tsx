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
import { WelcomePreview } from "@/app/components/welcome-preview";
import { welcomeExample } from "@/app/lib/welcome-example";
import { ModerationPreview } from "@/app/components/moderation-preview";
import { showModerationExample } from "@/app/lib/moderation-example";
import { TicketPanelPreview } from "@/app/components/ticket-panel-preview";
import { ticketExample } from "@/app/lib/ticket-example";
import { VerificationPreview } from "@/app/components/verification-preview";
import { verificationExample } from "@/app/lib/verification-example";
import { responderExample, responderHealthSample } from "@/app/lib/responder-example";
import { EventDestinationPreview } from "@/app/components/event-destination-preview";
import { eventDestinations } from "@/app/lib/events-example";
import { EventStudioPreview } from "@/app/components/event-studio-preview";
import { eventStudioExample } from "@/app/lib/event-studio-example";
import { TranslationDestinationPreview } from "@/app/components/translation-destination-preview";
import { translationDestinations } from "@/app/lib/translation-destinations";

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
  const welcome = welcomeExample(context, moduleId);
  const verification = verificationExample(context, moduleId);
  const responder = responderExample(context, moduleId, responderHealthSample);
  const events = moduleId === "events";
  const eventSample = eventStudioExample(context, moduleId);
  const destinations = events ? eventDestinations(context, moduleId) : translationDestinations(context, moduleId);
  const DestinationPreview = events ? EventDestinationPreview : TranslationDestinationPreview;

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
          {eventSample ? <EventStudioPreview key={guild.id} eventSample={eventSample} /> : null}
          <section className="app-card space-y-3">
            <h2 className="section-title">Routing and targets</h2>
            <RoleSelect options={objects.roles} />
            {events || moduleId === "translations-and-language-mesh" ? (
              destinations ? (
                <DestinationPreview key={guild.id} destinations={destinations} />
              ) : (
                <EmptyState
                  title={events ? "Event destinations unavailable" : "Translation destinations unavailable"}
                  detail="Check the server’s channels and webhook aliases before choosing a destination."
                />
              )
            ) : (
              <>
                <ChannelSelect options={objects.channels} />
                <WebhookAliasSelect aliases={objects.webhookAliases} moduleId={moduleId} />
              </>
            )}
          </section>
          <PermissionHealthPanel checks={health.checks} moduleName={name} />
        </>
      )}
      {moduleId === "activity-and-audit-logging" && launchStatus === "Launch" && objects && moduleData.status ? (
        <AuditNotificationPreview />
      ) : null}
      {ticket ? <TicketPanelPreview key={guild.id} example={ticket} /> : null}
      {showModerationExample(context, moduleId) ? (
        <div data-example="moderation-hierarchy">
          <ModerationPreview key={guild.id} />
        </div>
      ) : null}
      {welcome ? (
        <div data-example="welcome-goodbye">
          <WelcomePreview key={guild.id} {...welcome} />
        </div>
      ) : null}
      {verification ? <VerificationPreview key={guild.id} {...verification} /> : null}
      {responder ? (
        <section className="app-card" aria-labelledby="responder-intent-title">
          <h2 id="responder-intent-title" className="section-title">Automatic reply example</h2>
          <p className="section-subtitle">This example uses synthetic data. Auto-Responder stays disabled.</p>
          <div className="-mx-2 mt-4 min-w-0 space-y-2 rounded-lg border-l-4 border-amber-300 bg-slate-950/60 px-[10px] py-4 text-sm text-slate-300 sm:mx-0 sm:px-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="font-semibold text-slate-100">Message Content Intent required</h3>
              <code className="font-sans text-xs text-amber-200 sm:font-mono">{responder.state}</code>
            </div>
            <p>
              Without confirmed Message Content Intent, keyword and pattern rules skip messages in{" "}
              <bdi className="break-words font-medium text-slate-100">{responder.channelName}</bdi>.
            </p>
            <p>Ask the bot operator to verify this intent before testing automatic replies.</p>
          </div>
        </section>
      ) : null}
      <Link href={`/server/${guild.id}/modules`} className="inline-flex min-h-11 items-center text-sm text-cyan-200 underline">
        Back to modules
      </Link>
    </div>
  );
}
