import { serverObjectsSeed } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface RoleSelectProps {
  selectedId?: string;
}

export function RoleSelect({ selectedId }: RoleSelectProps): JSX.Element {
  return <DiscordObjectSelect label="Required role" options={serverObjectsSeed.roles} selectedId={selectedId} />;
}
