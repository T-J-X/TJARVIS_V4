import type { AccessTier } from "@/app/lib/dashboard-data";

interface AccessStatusBarProps {
  tier: AccessTier;
  healthSummary: string;
  onlineMembers: number;
  syncedChannels: number;
}

export function AccessStatusBar({
  tier,
  healthSummary,
  onlineMembers,
  syncedChannels,
}: AccessStatusBarProps): JSX.Element {
  return (
    <section className="app-card access-status">
      <div>
        <h2 className="section-title">Access &amp; Health</h2>
        <p className="section-subtitle">Tier: {tier}</p>
      </div>
      <p className="text-sm text-slate-200">{healthSummary}</p>
      <div className="mt-3 grid gap-2 text-sm sm:grid-cols-2">
        <p>Members: {onlineMembers}</p>
        <p>Synced channels: {syncedChannels}</p>
      </div>
    </section>
  );
}
