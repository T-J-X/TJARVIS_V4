import Link from "next/link";
import type { ReactNode } from "react";
import { ServerSelector } from "@/app/components/server-selector";
import { MobileBottomNav, ServerNavigation } from "@/app/components/mobile-bottom-nav";
import { FounderAccessChip } from "@/app/components/founder-access-chip";
import { guildLinkItems, guilds, type GuildSummary } from "@/app/lib/dashboard-data";

interface AppShellProps {
  guild: GuildSummary;
  children: ReactNode;
  title?: string;
}

export function AppShell({ guild, children, title = "Dashboard" }: AppShellProps): JSX.Element {
  const founderChip = guild.founderAccess?.isFounder && guild.founderAccess.isActive
    ? guild.founderAccess.label
    : "";

  return (
    <div className="app-shell">
      <header className="app-topbar">
        <div className="dashboard-brand">
          <div className="brand-identity">
            <p className="brand-wordmark"><span className="brand-mark" aria-hidden="true">TJ</span>TJARVIS</p>
            <span className="preview-label">Read-only preview</span>
          </div>
          <p className="brand-server">{title}</p>
          <Link className="switch-server md:hidden" href="/">
            Switch server
          </Link>
          {founderChip ? <FounderAccessChip label={founderChip} /> : null}
        </div>
      </header>

      <div className="app-main-shell">
        <aside className="dashboard-sidebar">
          <ServerSelector guilds={guilds.map(({ id, name }) => ({ id, name }))} activeGuildId={guild.id} />
          <ServerNavigation items={guildLinkItems} activeGuildId={guild.id} />
        </aside>

        <main className="dashboard-content-area">
          <div className="content-shell">{children}</div>
        </main>
      </div>

      <MobileBottomNav items={guildLinkItems} activeGuildId={guild.id} />
    </div>
  );
}
