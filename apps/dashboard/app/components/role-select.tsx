import type { PlaceholderObject } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface RoleSelectProps {
  options: PlaceholderObject[];
  selectedId?: string;
}

export function RoleSelect({ selectedId, options }: RoleSelectProps): JSX.Element {
  return <DiscordObjectSelect label="Required role" options={options} selectedId={selectedId} />;
}
