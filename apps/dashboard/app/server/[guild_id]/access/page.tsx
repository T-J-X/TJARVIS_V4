import { ServerAccess } from "@/app/components/server-access";
import { requireGuildContext } from "@/app/lib/server-context";

export default function AccessPage({ params }: { params: { guild_id: string } }): JSX.Element {
  return <ServerAccess context={requireGuildContext(params.guild_id)} />;
}
