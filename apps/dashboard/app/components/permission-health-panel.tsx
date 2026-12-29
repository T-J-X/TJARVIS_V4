import type { PermissionHealthItem } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface PermissionHealthPanelProps {
  checks: PermissionHealthItem[];
  moduleName: string;
  showLevels?: boolean;
}

export function PermissionHealthPanel({ checks, moduleName, showLevels = false }: PermissionHealthPanelProps): JSX.Element {
  return (
    <section className="app-card permission-health">
      <h2 className="section-title">Permission Health<span className={showLevels ? "sr-only" : undefined}> · {moduleName}</span></h2>
      <ul className="mt-3 space-y-2">
        {checks.map((item) => {
          const blocked = item.blocking || item.hardDenied;
          const label = item.capability === "discord.webhooks.manage" ? "Manage webhooks"
            : item.capability === "discord.events.create" ? "Create events" : undefined;
          return (
            <li key={item.capability} className="rounded border border-slate-700/70 p-3">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <p className="text-sm text-slate-100">
                    {showLevels && label ? <>{label}<span className="sr-only"> · {item.capability}</span></> : item.capability}
                  </p>
                  <p className="text-xs text-slate-300">{item.message}</p>
                </div>
                <ModuleHealthBadge
                  state={blocked ? "disabled" : "ready"}
                  healthState={blocked ? "missing_permission" : "ready"}
                  hasWarnings={item.severity !== "info" || !!item.softWarning}
                />
              </div>
              {showLevels ? (
                <dl className="permission-levels">
                  <div><dt>Requested</dt><dd>{item.requestedLevel ?? "Unavailable"}</dd></div>
                  <div><dt>Effective</dt><dd>{blocked ? "Blocked" : item.effectiveLevel ?? "Unavailable"}</dd></div>
                </dl>
              ) : null}
              <p className="mt-2 text-xs text-slate-300">{item.fixHint}</p>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
