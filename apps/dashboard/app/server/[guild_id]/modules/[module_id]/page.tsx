import Link from "next/link";
import {
  getGuildContext,
  type ModuleManifest,
  type ModuleHealth,
  type ModuleFeature,
} from "@/app/lib/dashboard-data";
import { ModuleCard } from "@/app/components/module-card";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";
import { ChannelSelect } from "@/app/components/channel-select";
import { RoleSelect } from "@/app/components/role-select";
import { WebhookAliasSelect } from "@/app/components/webhook-alias-select";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";
import { EmptyState } from "@/app/components/empty-state";

export default function ModuleDetailPage({
  params,
}: {
  params: { guild_id: string; module_id: string };
}): JSX.Element {
  const context = getGuildContext(params.guild_id);
  const moduleData = context.modules.find((item) => item.moduleId === params.module_id);
  const health = context.moduleHealth[params.module_id];
  const features = context.moduleFeatures[params.module_id] ?? [];

  if (!moduleData || !health) {
    return <EmptyState title="Module unavailable" detail="This module placeholder is not present in the scaffold." />;
  }

  return (
    <div className="space-y-4">
      <h1 className="section-title">{moduleData.name} module</h1>
      <ModuleCard
        module={moduleData as ModuleManifest}
        health={health as ModuleHealth}
      />
      <section className="app-card">
        <h2 className="section-title">Feature flags (placeholder)</h2>
        <ul className="mt-3 list-disc pl-5 text-sm text-slate-100">
          {features.map((feature: ModuleFeature) => (
            <li key={feature.id}>
              {feature.label} {feature.enabled ? "✓" : "-"}
            </li>
          ))}
        </ul>
      </section>
      <section className="app-card space-y-3">
        <h2 className="section-title">Routing and targets</h2>
        <RoleSelect />
        <ChannelSelect />
        <WebhookAliasSelect />
        <DiscordObjectSelect
          label="Fallback role"
          options={[
            { id: "fallback", name: "No fallback" },
          ]}
          selectedId="fallback"
        />
      </section>
      <PermissionHealthPanel checks={health.checks} moduleName={moduleData.name} />
      <Link href={`/server/${params.guild_id}/modules`} className="inline-block text-sm text-cyan-200 underline">
        Back to modules
      </Link>
    </div>
  );
}
