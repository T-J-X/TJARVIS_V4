import type { PlaceholderObject } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface ChannelSelectProps {
  options: PlaceholderObject[];
  selectedId?: string;
}

export function ChannelSelect({ selectedId, options }: ChannelSelectProps): JSX.Element {
  return <DiscordObjectSelect label="Target channel" options={options} selectedId={selectedId} />;
}
