import Link from "next/link";
import type { ReactNode } from "react";
import { ServerSelector } from "@/app/components/server-selector";
import { MobileBottomNav } from "@/app/components/mobile-bottom-nav";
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
          <p className="brand-mark">TJ</p>
          <div className="min-w-0">
            <h1 className="text-lg font-semibold">{title}</h1>
            <p className="text-xs text-slate-300">Read-only preview</p>
          </div>
          <Link className="inline-flex min-h-11 items-center text-sm text-cyan-200 md:hidden" href="/">
            Switch server
          </Link>
          {founderChip ? <FounderAccessChip label={founderChip} /> : null}
        </div>
      </header>

      <div className="app-main-shell">
        <aside className="dashboard-sidebar">
          <ServerSelector guilds={guilds.map(({ id, name }) => ({ id, name }))} activeGuildId={guild.id} />
          <nav className="sidebar-nav" aria-label="Server navigation">
            {guildLinkItems.map((link) => (
              <Link key={link.key} href={`/server/${guild.id}/${link.path}`} className="nav-link">
                {link.label}
              </Link>
            ))}
          </nav>
        </aside>

        <section className="dashboard-content-area">
          <div className="content-shell">{children}</div>
        </section>
      </div>

      <MobileBottomNav items={guildLinkItems} activeGuildId={guild.id} />
    </div>
  );
}
