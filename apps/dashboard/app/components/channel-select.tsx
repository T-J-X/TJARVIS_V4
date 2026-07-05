import { serverObjectsSeed } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface ChannelSelectProps {
  selectedId?: string;
}

export function ChannelSelect({ selectedId }: ChannelSelectProps): JSX.Element {
  return <DiscordObjectSelect label="Target channel" options={serverObjectsSeed.channels} selectedId={selectedId} />;
}
