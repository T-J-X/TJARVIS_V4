import Link from "next/link";
import {
  accessChecksSeed,
  getGuildContext,
} from "@/app/lib/dashboard-data";
import { AccessStatusBar } from "@/app/components/access-status-bar";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";
import { PublishBar } from "@/app/components/publish-bar";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";

export default function GuildSetupPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = getGuildContext(params.guild_id);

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
        <h2 className="section-title">Setup Checklist</h2>
        <PermissionHealthPanel checks={accessChecksSeed} moduleName="Guild baseline" />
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
