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
      <a className="skip-navigation" href="#dashboard-main">Skip to content</a>
      <header className="app-topbar">
        <div className="dashboard-brand">
          <div className="brand-identity">
            <p className="brand-wordmark"><span className="brand-mark" aria-hidden="true">TJ</span>TJARVIS</p>
            <span className="preview-label">
              <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
                <path d="M2 12Q12 -3 22 12Q12 27 2 12Z" />
                <circle cx="12" cy="12" r="3" />
              </svg>
              Read-only preview
            </span>
          </div>
          <div className="brand-server">
            <span className="server-monogram" aria-hidden="true">{guild.icon}</span>
            <span className="md:hidden">{title}</span>
            <ServerSelector guilds={guilds.map(({ id, name }) => ({ id, name }))} activeGuildId={guild.id} />
          </div>
          <Link className="switch-server md:hidden" href="/">
            Switch server
            <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
              <path d="M3 8h17l-4-4M21 16H4l4 4" />
            </svg>
          </Link>
          {founderChip ? <FounderAccessChip label={founderChip} /> : null}
        </div>
      </header>

      <div className="app-main-shell">
        <aside className="dashboard-sidebar">
          <div className="server-sidebar-body">
            <p className="sidebar-label">Workspace</p>
            <ServerNavigation items={guildLinkItems} activeGuildId={guild.id} />
            <div className="server-summary">
              <p className="sidebar-label">Server setup</p>
              <p>{guild.healthSummary}</p>
              <Link href={`/server/${guild.id}/setup`}>
                Check setup
                <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
                  <path d="M4 12h15m-6-6 6 6-6 6" />
                </svg>
              </Link>
            </div>
          </div>
        </aside>
        <main className="dashboard-content-area" id="dashboard-main" tabIndex={-1}>
          <div className="content-shell">{children}</div>
        </main>
      </div>

      <MobileBottomNav items={guildLinkItems} activeGuildId={guild.id} />
    </div>
  );
}
