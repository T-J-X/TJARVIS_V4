import { requireGuildContext } from "@/app/lib/server-context";
import Link from "next/link";

export default function ServerHomePage({ params }: { params: { guild_id: string } }): JSX.Element {
  const { guild } = requireGuildContext(params.guild_id);
  return (
    <div className="app-card">
      <h1 className="section-title">Server overview</h1>
      <p className="section-subtitle">{guild.healthSummary}</p>
      <div className="flex flex-wrap gap-x-6">
        <Link href={`/server/${guild.id}/setup`} className="inline-flex min-h-11 items-center text-sm text-cyan-200 underline">
          Open setup
        </Link>
        <Link href={`/server/${guild.id}/modules`} className="inline-flex min-h-11 items-center text-sm text-cyan-200 underline">
          Browse modules
        </Link>
      </div>
    </div>
  );
}
