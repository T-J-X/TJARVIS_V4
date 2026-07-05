import type { PlaceholderObject } from "@/app/lib/dashboard-data";

interface DiscordObjectSelectProps {
  label: string;
  selectedId?: string;
  options: PlaceholderObject[];
}

export function DiscordObjectSelect({
  label,
  selectedId,
  options,
}: DiscordObjectSelectProps): JSX.Element {
  return (
    <label className="block space-y-1 text-sm text-slate-100">
      <span>{label}</span>
      <select className="t-dashboard-select" defaultValue={selectedId}>
        <option value="">Select option</option>
        {options.map((option) => (
          <option key={option.id} value={option.id}>
            {option.name}
          </option>
        ))}
      </select>
    </label>
  );
}
