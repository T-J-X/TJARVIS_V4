import type { PlaceholderObject } from "@/app/lib/dashboard-data";

interface DiscordObjectSelectProps {
  label: string;
  selectedId?: string;
  options: PlaceholderObject[];
  disabled?: boolean;
  onSelectionChange?: (id: string) => void;
}

export function DiscordObjectSelect({
  label,
  selectedId,
  options,
  disabled,
  onSelectionChange,
}: DiscordObjectSelectProps): JSX.Element {
  return (
    <label className="block space-y-1 text-sm text-slate-100">
      <span>{label}</span>
      <select
        className="t-dashboard-select disabled:cursor-not-allowed disabled:text-slate-400"
        disabled={disabled}
        {...(onSelectionChange
          ? { value: selectedId ?? "", onChange: (event) => onSelectionChange(event.currentTarget.value) }
          : { defaultValue: selectedId })}
      >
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
