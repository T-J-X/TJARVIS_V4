import type { ModuleFeature, ModuleHealth } from "@/app/lib/dashboard-data";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";

interface ModuleSettingsPreviewProps {
  moduleName: string;
  features: ModuleFeature[];
  health: ModuleHealth;
}

export function ModuleSettingsPreview({ moduleName, features, health }: ModuleSettingsPreviewProps): JSX.Element {
  return (
    <div className="inspector-settings">
      <section className="app-card feature-sample" aria-labelledby="feature-title">
        <h2 className="section-title" id="feature-title">Feature preview</h2>
        <p className="section-subtitle">Sample settings for this server</p>
        {features.length ? (
          <dl>
            {features.map((feature) => (
              <div key={feature.id}>
                <dt>{feature.label}</dt>
                <dd data-on={feature.enabled}>{feature.enabled ? "On" : "Off"}</dd>
              </div>
            ))}
          </dl>
        ) : (
          <p className="section-subtitle">No feature settings are available.</p>
        )}
      </section>
      <PermissionHealthPanel checks={health.checks} moduleName={moduleName} showLevels />
    </div>
  );
}
