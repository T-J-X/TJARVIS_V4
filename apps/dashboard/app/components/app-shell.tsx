import Link from "next/link";
import type { ReactNode } from "react";
import { ServerSelector } from "@/app/components/server-selector";
import { MobileBottomNav } from "@/app/components/mobile-bottom-nav";
import { FounderAccessChip } from "@/app/components/founder-access-chip";
import { guildLinkItems, guilds } from "@/app/lib/dashboard-data";

interface AppShellProps {
  activeGuildId: string;
  children: ReactNode;
  title?: string;
}

export function AppShell({ activeGuildId, children, title = "Dashboard" }: AppShellProps): JSX.Element {
  const guild = guilds.find((item) => item.id === activeGuildId) ?? guilds[0];
  const founderChip = guild.founderAccess?.isFounder && guild.founderAccess.isActive
    ? guild.founderAccess.label
    : "";

  return (
    <div className="app-shell">
      <header className="app-topbar">
        <div className="dashboard-brand">
          <p className="brand-mark">TJ</p>
          <div>
            <h1 className="text-lg font-semibold">{title}</h1>
            <p className="text-xs text-slate-300">Static scaffold · no runtime API calls</p>
          </div>
          {founderChip ? <FounderAccessChip label={founderChip} /> : null}
        </div>
      </header>

      <div className="app-main-shell">
        <aside className="dashboard-sidebar">
          <ServerSelector guilds={guilds} activeGuildId={guild.id} />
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

      <MobileBottomNav activeGuildId={guild.id} />
    </div>
  );
}
