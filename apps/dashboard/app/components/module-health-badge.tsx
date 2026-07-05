interface ModuleHealthBadgeProps {
  state: "ready" | "needs_setup" | "disabled";
  healthState: "ready" | "needs_setup" | "missing_permission" | "broken_reference" | "sync_required";
  hasWarnings: boolean;
}

export function ModuleHealthBadge({ state, healthState, hasWarnings }: ModuleHealthBadgeProps): JSX.Element {
  const label = hasWarnings || state === "needs_setup" || healthState !== "ready" ? "Attention" : "Active";
  const tone = hasWarnings || healthState === "missing_permission" ? "warning" : "ready";

  return (
    <span className={`module-status-badge module-status-${tone}`}>
      {label} ({state})
    </span>
  );
}
