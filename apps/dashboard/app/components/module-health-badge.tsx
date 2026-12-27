interface ModuleHealthBadgeProps {
  state: "ready" | "needs_setup" | "disabled";
  healthState: "ready" | "needs_setup" | "missing_permission" | "broken_reference" | "sync_required";
  hasWarnings: boolean;
}

export function ModuleHealthBadge({ state, healthState, hasWarnings }: ModuleHealthBadgeProps): JSX.Element {
  const needsAttention = hasWarnings || state === "needs_setup" || healthState !== "ready";
  const label = state === "disabled" ? "Disabled" : needsAttention ? "Attention" : "Active";
  const tone = state === "disabled" ? "disabled" : needsAttention ? "warning" : "ready";

  return (
    <span className={`module-status-badge module-status-${tone}`}>
      {label}
    </span>
  );
}
