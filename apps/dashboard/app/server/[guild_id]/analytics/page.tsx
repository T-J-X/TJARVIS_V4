import { requireGuildContext } from "@/app/lib/server-context";
import { EmptyState } from "@/app/components/empty-state";
import { PublishBar } from "@/app/components/publish-bar";
import { TabletSplitPanel } from "@/app/components/tablet-split-panel";

function MetricsCard({ title, value }: { title: string; value: string }): JSX.Element {
  return (
    <section className="app-card">
      <h3 className="section-title">{title}</h3>
      <p className="text-2xl font-semibold">{value}</p>
    </section>
  );
}

export default function AnalyticsPage({ params }: { params: { guild_id: string } }): JSX.Element {
  const { guild, metrics } = requireGuildContext(params.guild_id);
  if (!metrics?.length) {
    return (
      <div className="space-y-4">
        <h1 className="section-title">Analytics preview</h1>
        <EmptyState title="Analytics unavailable" detail="No metrics are available for this server." />
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <h1 className="section-title">Analytics preview</h1>
      <PublishBar message={`Sample metrics for ${guild.name}.`} />
      <TabletSplitPanel
        primary={
          <div className="grid gap-3 sm:grid-cols-2">
            {metrics.map((metric) => <MetricsCard key={metric.title} {...metric} />)}
          </div>
        }
        secondary={
          <section className="app-card">
            <h3 className="section-title">Readiness notes</h3>
            <p className="section-subtitle">No telemetry source is wired in this slice.</p>
          </section>
        }
      />
    </div>
  );
}
