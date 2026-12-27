"use client";

import { useRouter } from "next/navigation";
import type { GuildSummary } from "@/app/lib/dashboard-data";

interface ServerSelectorProps {
  guilds: Pick<GuildSummary, "id" | "name">[];
  activeGuildId: string;
}

export function ServerSelector({ guilds, activeGuildId }: ServerSelectorProps): JSX.Element {
  const router = useRouter();

  return (
    <section className="app-card">
      <h2 className="section-title">Server</h2>
      <label htmlFor="server-selector" className="sr-only">
        Select server
      </label>
      <select
        id="server-selector"
        className="t-dashboard-select mt-2 min-h-11"
        value={activeGuildId}
        onChange={(event) => {
          const selected = guilds.find((guild) => guild.id === event.target.value);
          if (selected && selected.id !== activeGuildId) {
            router.push(`/server/${selected.id}/setup`);
          }
        }}
      >
        {guilds.map((guild) => (
          <option key={guild.id} value={guild.id}>
            {guild.name}
          </option>
        ))}
      </select>
    </section>
  );
}
