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
    <div className="server-switcher">
      <label className="sr-only" htmlFor="server-selector">
        Select server
      </label>
      <select
        id="server-selector"
        className="min-h-11"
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
      <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
        <path d="m6 9 6 6 6-6" />
      </svg>
    </div>
  );
}
