import { getGuildContext, accessChecksSeed } from "@/app/lib/dashboard-data";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";
import { AccessStatusBar } from "@/app/components/access-status-bar";

export default function AccessPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = getGuildContext(params.guild_id);

  return (
    <div className="space-y-4">
      <AccessStatusBar
        tier={context.guild.accessTier}
        healthSummary={context.guild.healthSummary}
        onlineMembers={context.guild.onlineMembers}
        syncedChannels={context.guild.syncedChannels}
      />
      <PermissionHealthPanel checks={accessChecksSeed} moduleName="Guild permissions" />
    </div>
  );
}
