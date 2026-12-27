import type { PermissionHealthItem } from "@/app/lib/dashboard-data";
import { ModuleHealthBadge } from "@/app/components/module-health-badge";

interface PermissionHealthPanelProps {
  checks: PermissionHealthItem[];
  moduleName: string;
}

export function PermissionHealthPanel({ checks, moduleName }: PermissionHealthPanelProps): JSX.Element {
  return (
    <section className="app-card">
      <h2 className="section-title">Permission Health · {moduleName}</h2>
      <ul className="mt-3 space-y-2">
        {checks.map((item) => {
          const blocked = item.blocking || item.hardDenied;
          return (
            <li key={item.capability} className="rounded border border-slate-700/70 p-3">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <p className="text-sm text-slate-100">{item.capability}</p>
                  <p className="text-xs text-slate-300">{item.message}</p>
                </div>
                <ModuleHealthBadge
                  state={blocked ? "disabled" : "ready"}
                  healthState={blocked ? "missing_permission" : "ready"}
                  hasWarnings={item.severity !== "info" || !!item.softWarning}
                />
              </div>
              <p className="mt-2 text-xs text-slate-300">Hint: {item.fixHint}</p>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
