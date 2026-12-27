import { requireGuildContext } from "@/app/lib/server-context";
import Link from "next/link";

export default function ServerHomePage({ params }: { params: { guild_id: string } }): JSX.Element {
  const { guild } = requireGuildContext(params.guild_id);
  return (
    <main className="app-card">
      <h1 className="section-title">Server overview</h1>
      <p className="section-subtitle">{guild.healthSummary}</p>
      <Link href={`/server/${guild.id}/setup`} className="inline-flex min-h-11 items-center text-sm text-cyan-200 underline">
        Open setup
      </Link>
    </main>
  );
}
