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
  return (
    <div className="space-y-4">
      <h1 className="section-title">Analytics (placeholder)</h1>
      <PublishBar message={`Placeholder analytics view for guild ${params.guild_id}.`} />
      <TabletSplitPanel
        primary={
          <div className="grid gap-3 sm:grid-cols-2">
            <MetricsCard title="Events published" value="128" />
            <MetricsCard title="Webhook calls" value="902" />
            <MetricsCard title="Success ratio" value="98.7%" />
            <MetricsCard title="Avg latency" value="120ms" />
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
