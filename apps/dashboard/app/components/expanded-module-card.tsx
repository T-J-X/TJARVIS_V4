import type { ModuleListing, ModuleHealth } from "@/app/lib/dashboard-data";
import { ModuleCard } from "@/app/components/module-card";

interface ExpandedModuleCardProps {
  module: ModuleListing;
  health: ModuleHealth;
  guildId: string;
}

export function ExpandedModuleCard({ module, health, guildId }: ExpandedModuleCardProps): JSX.Element {
  return (
    <ModuleCard module={module} guildId={guildId}>
      <details className="module-checks">
        <summary>{health.summary}</summary>
        {typeof module.status?.enabled === "boolean" ? (
          <p>Module {module.status.enabled ? "enabled" : "disabled"}</p>
        ) : null}
        <p>{health.details}</p>
        <ul>
          {health.checks.map((check) => (
            <li key={check.capability}>{check.message}</li>
          ))}
        </ul>
      </details>
    </ModuleCard>
  );
}
