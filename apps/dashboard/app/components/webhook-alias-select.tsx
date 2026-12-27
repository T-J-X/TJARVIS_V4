import { getWebhookAliasesForScope, type WebhookAliasPublic } from "@/app/lib/dashboard-data";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

interface WebhookAliasSelectProps {
  selectedId?: string;
  aliases: WebhookAliasPublic[];
  moduleId: string;
  channelId?: string;
}

export function WebhookAliasSelect({
  aliases,
  selectedId,
  moduleId,
  channelId,
}: WebhookAliasSelectProps): JSX.Element {
  const matches = getWebhookAliasesForScope(aliases, { moduleId, channelId });

  return (
    <DiscordObjectSelect
      label="Webhook alias"
      options={matches.map((alias) => ({ id: alias.id, name: alias.name }))}
      selectedId={selectedId}
    />
  );
}
