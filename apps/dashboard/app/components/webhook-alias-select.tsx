import { getWebhookAliasesForScope } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface WebhookAliasSelectProps {
  selectedId?: string;
  moduleId?: string;
  channelId?: string;
}

export function WebhookAliasSelect({
  selectedId,
  moduleId,
  channelId,
}: WebhookAliasSelectProps): JSX.Element {
  const aliases = getWebhookAliasesForScope({ moduleId, channelId });

  return (
    <DiscordObjectSelect
      label="Webhook alias"
      options={aliases.map((alias) => ({ id: alias.id, name: alias.name }))}
      selectedId={selectedId}
    />
  );
}
