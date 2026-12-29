import { permissionDisplayLevel, type PermissionHealthItem } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface PermissionHealthPanelProps {
  checks: PermissionHealthItem[];
  moduleName: string;
  showLevels?: boolean;
  compact?: boolean;
}

export function PermissionHealthPanel({ checks, moduleName, showLevels = false, compact = false }: PermissionHealthPanelProps): JSX.Element {
  return (
    <div className={compact ? "permission-health" : "app-card permission-health"}>
      {!compact && <h2 className="section-title">Permission Health<span className={showLevels ? "sr-only" : undefined}> · {moduleName}</span></h2>}
      <ul className="mt-3 space-y-2">
        {checks.map((item) => {
          const blocked = item.blocking || item.hardDenied;
          const label = item.capability === "discord.webhooks.manage" ? "Manage webhooks"
            : item.capability === "discord.events.create" ? "Create events" : undefined;
          return (
            <li key={item.capability} className="rounded border border-slate-700/70 p-3">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <p className="text-sm font-semibold text-slate-100">
                    {showLevels && label ? <>{label}{!compact && <span className="sr-only"> · {item.capability}</span>}</> : item.capability}
                  </p>
                  <p className="text-xs text-slate-300">{item.message}</p>
                </div>
                {compact ? (
                  <span className="sr-only">{blocked ? "Blocked" : "Permission check"}</span>
                ) : (
                  <ModuleHealthBadge
                    state={blocked ? "disabled" : "ready"}
                    healthState={blocked ? "missing_permission" : "ready"}
                    hasWarnings={item.severity !== "info" || !!item.softWarning}
                  />
                )}
              </div>
              {showLevels ? (
                <dl className="permission-levels">
                  <div><dt>Requested</dt><dd>{item.requestedLevel ?? "Unavailable"}</dd></div>
                  <div><dt>Effective</dt><dd>{permissionDisplayLevel(item)}</dd></div>
                </dl>
              ) : null}
              <p className="mt-2 text-xs text-slate-300">{item.fixHint}</p>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
