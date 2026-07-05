import Link from "next/link";
import {
  accessChecksSeed,
  getGuildContext,
  getGuildSetupState,
  type GuildSetupState,
} from "@/app/lib/dashboard-data";
import { AccessStatusBar } from "@/app/components/access-status-bar";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";
import { PublishBar } from "@/app/components/publish-bar";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";

const setupStateToBadge = (state: GuildSetupState["publishReadiness"]["state"]): string => {
  switch (state) {
    case "complete":
      return "Ready";
    case "blocked":
      return "Blocked";
    case "in_progress":
      return "In progress";
    case "not_started":
      return "Not started";
    case "ready":
      return "Ready";
  }
};

const installStateToBadge = (state: GuildSetupState["botInstall"]["state"]): string => {
  switch (state) {
    case "not_started":
      return "Not started";
    case "ready_to_authorize":
      return "Ready to authorize";
    case "authorized":
      return "Authorized";
    case "sync_required":
      return "Sync required";
    case "ready":
      return "Ready";
    case "blocked":
      return "Blocked";
  }
};

const discordSyncStateToBadge = (state: GuildSetupState["discordSync"]["readiness"]["state"]): string => {
  switch (state) {
    case "complete":
      return "Ready";
    case "blocked":
      return "Blocked";
    case "in_progress":
      return "In progress";
    case "not_started":
      return "Not started";
    case "ready":
      return "Ready";
  }
};

export default function GuildSetupPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = getGuildContext(params.guild_id);
  const setupState = getGuildSetupState(params.guild_id);

  return (
    <div className="space-y-4">
      <PublishBar message="Ready to publish runtime configuration to target guild." />
      <AccessStatusBar
        tier={context.guild.accessTier}
        healthSummary={context.guild.healthSummary}
        onlineMembers={context.guild.onlineMembers}
        syncedChannels={context.guild.syncedChannels}
      />
      <section className="app-card">
        <h2 className="section-title">Setup wizard (placeholder)</h2>
        <p className="section-subtitle">Static scaffold checklist and seed state.</p>
        <ul className="mt-3 space-y-2 text-sm">
          {setupState.steps.map((step) => (
            <li key={step.id} className="rounded border border-slate-700/70 p-3">
              <div className="flex items-center justify-between gap-3">
                <span className="text-slate-100">{step.title}</span>
                <span className="text-xs text-slate-300 uppercase">{step.state}</span>
              </div>
              <p className="mt-1 text-xs text-slate-300">{step.message}</p>
            </li>
          ))}
        </ul>
      </section>
      <section className="app-card">
        <h2 className="section-title">Bot install placeholder</h2>
        <p className="section-subtitle mt-2">
          {installStateToBadge(setupState.botInstall.state)} · {setupState.botInstall.message}
        </p>
        <p className="mt-2 text-xs text-slate-300">
          Invite link available: {setupState.botInstall.inviteLinkAvailable ? "Yes" : "No"}
        </p>
        <p className="mt-1 text-xs text-slate-300">
          Invite placeholder: {setupState.botInstall.invitePlaceholder.url}
        </p>
        <p className="mt-2 text-xs text-slate-300">
          Required scopes: {setupState.botInstall.scopes.requiredScopes.join(", ")}
        </p>
        <p className="mt-1 text-xs text-slate-300">
          Optional scopes: {setupState.botInstall.scopes.optionalScopes.join(", ") || "none"}
        </p>
        <p className="mt-1 text-xs text-slate-300">Missing scopes: {setupState.botInstall.scopes.missingScopes.join(", ") || "none"}</p>
        <p className="mt-2 text-xs text-slate-300">Prompt: {setupState.botInstall.scopes.prompt}</p>
      </section>
      <section className="app-card">
        <h2 className="section-title">Discord sync readiness</h2>
        <p className="section-subtitle mt-2">
          {discordSyncStateToBadge(setupState.discordSync.readiness.state)} · {setupState.discordSync.readiness.message}
        </p>
        <p className="mt-2 text-xs text-slate-300">
          Required targets: {setupState.discordSync.readiness.requiredTargets.join(", ")}
        </p>
        <p className="mt-1 text-xs text-slate-300">
          Completed targets: {setupState.discordSync.readiness.completedTargets.join(", ") || "none"}
        </p>
        <p className="mt-1 text-xs text-slate-300">
          Blocked targets: {setupState.discordSync.readiness.blockedTargets.join(", ") || "none"}
        </p>
        <p className="mt-2 text-xs text-slate-300">Publish ready: {setupState.discordSync.readiness.readyForPublish ? "Yes" : "No"}</p>
      </section>
      <section className="app-card">
        <h2 className="section-title">Setup Checklist</h2>
        <PermissionHealthPanel checks={accessChecksSeed} moduleName="Guild baseline" />
      </section>
      <section className="app-card">
        <h2 className="section-title">Publish readiness</h2>
        <p className="section-subtitle mt-2">
          {setupStateToBadge(setupState.publishReadiness.state)} · {setupState.publishReadiness.message}
        </p>
        <p className="mt-2 text-xs text-slate-300">
          Selected starter modules: {setupState.starterModules.selectedIds.join(", ") || "none"}
        </p>
      </section>
      <section className="app-card">
        <h2 className="section-title">Quick actions</h2>
        <div className="mt-3 flex flex-col gap-3 sm:flex-row">
          <ModuleHealthBadge state="ready" healthState="ready" hasWarnings={false} />
          <Link href={`/server/${context.guild.id}/modules`} className="inline-block rounded bg-slate-700 px-3 py-2 text-sm">
            Open modules
          </Link>
          <Link href={`/server/${context.guild.id}/access`} className="inline-block rounded bg-slate-700 px-3 py-2 text-sm">
            Review permissions
          </Link>
        </div>
      </section>
    </div>
  );
}
