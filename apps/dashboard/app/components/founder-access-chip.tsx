interface FounderAccessChipProps {
  label: string;
}

export function FounderAccessChip({ label }: FounderAccessChipProps): JSX.Element {
  return (
    <span className="founder-chip" role="status" aria-label="Founder access state">
      {label}
    </span>
  );
}
