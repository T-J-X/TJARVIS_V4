import { EmptyState } from "@/app/components/empty-state";
import { requireGuildContext } from "@/app/lib/server-context";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";
import { AccessStatusBar } from "@/app/components/access-status-bar";

export default function AccessPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const context = requireGuildContext(params.guild_id);

  return (
    <div className="space-y-4">
      <h1 className="section-title">Server access</h1>
      <AccessStatusBar
        tier={context.guild.accessTier}
        healthSummary={context.guild.healthSummary}
        onlineMembers={context.guild.onlineMembers}
        syncedChannels={context.guild.syncedChannels}
      />
      {context.setup?.permissionSnapshot.checks.length ? (
        <PermissionHealthPanel checks={context.setup.permissionSnapshot.checks} moduleName="Guild permissions" />
      ) : (
        <EmptyState title="Permissions unavailable" detail="There are no verified permission checks for this server." />
      )}
    </div>
  );
}
