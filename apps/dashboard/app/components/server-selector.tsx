import Link from "next/link";
import type { GuildSummary } from "@/app/lib/dashboard-data";

interface ServerSelectorProps {
  guilds: GuildSummary[];
  activeGuildId: string;
}

export function ServerSelector({ guilds, activeGuildId }: ServerSelectorProps): JSX.Element {
  return (
    <section className="app-card">
      <h2 className="section-title">Server</h2>
      <label htmlFor="server-selector" className="sr-only">
        Select server
      </label>
      <select id="server-selector" className="t-dashboard-select" defaultValue={activeGuildId}>
        {guilds.map((guild) => (
          <option key={guild.id} value={guild.id}>
            {guild.icon} {guild.name}
          </option>
        ))}
      </select>
      <div className="mt-2 text-xs text-slate-300">
        Quick-switch is scaffold-only. Route links use the selected guild path for now.
      </div>
      <div className="mt-3 flex flex-wrap gap-2 text-xs">
        {guilds.map((guild) => (
          <Link
            href={`/server/${guild.id}/setup`}
            key={guild.id}
            className={`rounded-full border px-3 py-1 ${
              guild.id === activeGuildId
                ? "border-cyan-300 bg-cyan-400/20 text-cyan-50"
                : "border-slate-600 text-slate-200"
            }`}
          >
            {guild.name}
          </Link>
        ))}
      </div>
    </section>
  );
}
