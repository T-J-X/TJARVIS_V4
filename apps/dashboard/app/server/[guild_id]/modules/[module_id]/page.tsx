import { notFound } from "next/navigation";
import { requireGuildContext } from "@/app/lib/server-context";
import { ModuleOverview } from "@/app/components/module-overview";
import { ModuleSettingsPreview } from "@/app/components/module-settings-preview";
import { inspectModuleExample } from "@/app/lib/module-inspection";
import { RoleSelect } from "@/app/components/role-select";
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
import { TranslationMeshPreview } from "@/app/components/translation-mesh-preview";
import { translationMeshExample } from "@/app/lib/translation-mesh-example";
import { translationRouteExample } from "@/app/lib/translation-route-example";
import { ChannelRenamePreview } from "@/app/components/channel-rename-preview";
import { channelRenameExample } from "@/app/lib/channel-rename-example";

export default function ModuleDetailPage({
  params,
}: {
  params: { guild_id: string; module_id: string };
}): JSX.Element {
  const context = requireGuildContext(params.guild_id);
  const moduleData = context.modules.find((item) => item?.moduleId === params.module_id);
  if (!moduleData) notFound();

  const { moduleId, name, launchStatus } = moduleData;
  const { objects, guild } = context;
  const { access, configuration } = inspectModuleExample(context, moduleId);
  const roadmap = launchStatus === "Roadmap";
  const ticket = ticketExample(context, moduleId);
  const rename = channelRenameExample(context, moduleId);
  const welcome = welcomeExample(context, moduleId);
  const verification = verificationExample(context, moduleId);
  const responder = responderExample(context, moduleId, responderHealthSample);
  const events = moduleId === "events";
  const eventSample = configuration ? eventStudioExample(context, moduleId) : undefined;
  const resolveDestination = events ? eventDestinations : translationDestinations;
  const destinations = configuration ? resolveDestination(context, moduleId) : undefined;
  const mesh = configuration ? translationMeshExample(context, moduleId) : undefined;
  const DestinationPreview = events ? EventDestinationPreview : TranslationDestinationPreview;

  return (
    <div className="module-inspector">
      <ModuleOverview module={moduleData} guildId={guild.id} access={access} />
      {eventSample ? <EventStudioPreview key={guild.id} eventSample={eventSample} /> : null}
      {mesh ? <TranslationMeshPreview key={guild.id} sources={mesh} options={translationRouteExample(context, moduleId)} /> : null}
      {roadmap || !objects || !configuration ? (
        <EmptyState
          title={roadmap ? "On the roadmap" : "Configuration unavailable"}
          detail={roadmap ? "This module is not available at launch." : access === "Locked"
            ? "This server has no confirmed grant for this module in the preview."
            : "There is no configuration preview for this server and module."}
        />
      ) : (
        <div className="inspector-grid">
          <section className="app-card inspector-routing" aria-labelledby="routing-title">
            <h2 className="section-title" id="routing-title" tabIndex={-1}>Routing and targets</h2>
            <div className="inspector-check" data-health={configuration.health.state}>
              <h3>{configuration.health.summary}</h3>
              <p>{configuration.health.details}</p>
            </div>
            {configuration.roleNames ? (
              <div>
                <RoleSelect key={guild.id + "/" + moduleId} roleNames={configuration.roleNames} />
                <p className="section-subtitle mt-1">Trying a role here won’t change permissions.</p>
              </div>
            ) : (
              <p className="section-subtitle">Role choices unavailable</p>
            )}
            {events || moduleId === "translations-and-language-mesh" ? (
              destinations ? (
                <DestinationPreview key={guild.id} destinations={destinations} />
              ) : (
                <EmptyState
                  title={events ? "Event destinations unavailable" : "Translation destinations unavailable"}
                  detail="Check the server’s channels and webhook aliases before choosing a destination."
                />
              )
            ) : null}
          </section>
          <ModuleSettingsPreview moduleName={name} features={configuration.features} health={configuration.health} />
        </div>
      )}
      {moduleId === "activity-and-audit-logging" && launchStatus === "Launch" && objects && moduleData.status ? (
        <AuditNotificationPreview />
      ) : null}
      {ticket ? <TicketPanelPreview key={guild.id} example={ticket} /> : null}
      {rename ? <ChannelRenamePreview key={guild.id} example={rename} /> : null}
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
    </div>
  );
}
