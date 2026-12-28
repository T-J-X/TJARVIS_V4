import type { ModuleListing } from "@/app/lib/dashboard-data";

type ModuleHealthBadgeProps = Pick<NonNullable<ModuleListing["status"]>, "state" | "healthState" | "hasWarnings">;

export function healthLabel({ state, healthState, hasWarnings }: ModuleHealthBadgeProps) {
  if (state === "disabled") return "Disabled";
  if (hasWarnings || state === "needs_setup" || healthState !== "ready") return "Attention";
  return "Active";
}

export function displayStatus(module: ModuleListing) {
  if (module.launchStatus === "Roadmap") return "Roadmap";
  return module.status ? healthLabel(module.status) : "No status";
}

export function ModuleHealthBadge(props: ModuleHealthBadgeProps): JSX.Element {
  const label = healthLabel(props);
  const tone = label === "Active" ? "ready" : label === "Attention" ? "warning" : "disabled";
  return <span className={`module-status-badge module-status-${tone}`}>{label}</span>;
}
