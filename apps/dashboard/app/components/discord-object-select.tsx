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
  const choices = (
    <>
      <option value="">Select option</option>
      {options.map((option) => (
        <option key={option.id} value={option.id}>
          {option.name}
        </option>
      ))}
    </>
  );

  return (
    <label className="block min-w-0 space-y-1 text-sm text-slate-100">
      <span>{label}</span>
      {onSelectionChange ? (
        // Native pickers clip long values on narrow screens. Keep the picker
        // over its entire wrapping label, with a single accessible name.
        <span className="relative block">
          <select
            className="peer absolute inset-0 h-full w-full cursor-pointer opacity-0 disabled:cursor-not-allowed"
            value={selectedId ?? ""}
            onChange={(event) => onSelectionChange(event.currentTarget.value)}
            disabled={disabled}
          >
            {choices}
          </select>
          <span
            aria-hidden="true"
            className="t-dashboard-select pointer-events-none flex items-center justify-between gap-2 peer-disabled:text-slate-400 peer-focus-visible:outline peer-focus-visible:outline-[3px] peer-focus-visible:outline-offset-[3px] peer-focus-visible:outline-cyan-200"
          >
            <bdi className="min-w-0 break-words">{options.find((item) => item.id === selectedId)?.name ?? "Select option"}</bdi>
            <svg width="16" height="16" viewBox="0 0 16 16" fill="none" className="shrink-0">
              <path d="m4 6 4 4 4-4" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" />
            </svg>
          </span>
        </span>
      ) : (
        <select
          className="t-dashboard-select disabled:cursor-not-allowed disabled:text-slate-400"
          disabled={disabled}
          defaultValue={selectedId}
        >
          {choices}
        </select>
      )}
    </label>
  );
}
