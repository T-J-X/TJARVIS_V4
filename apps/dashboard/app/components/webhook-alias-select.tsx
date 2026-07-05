import { serverObjectsSeed } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface WebhookAliasSelectProps {
  selectedId?: string;
}

export function WebhookAliasSelect({ selectedId }: WebhookAliasSelectProps): JSX.Element {
  return (
    <DiscordObjectSelect
      label="Webhook alias"
      options={serverObjectsSeed.webhookAliases.map((alias) => ({ id: alias.id, name: alias.name }))}
      selectedId={selectedId}
    />
  );
}
