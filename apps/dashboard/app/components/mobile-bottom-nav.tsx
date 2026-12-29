"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { guildLinkItems } from "@/app/lib/dashboard-data";

interface NavigationProps {
  activeGuildId: string;
  items: typeof guildLinkItems;
}

const paths = {
  setup: "M4 7h9m4 0h3M4 17h3m4 0h9M17 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0M11 17a2 2 0 1 1-4 0 2 2 0 1 1 4 0",
  modules: "M3 3h7v7H3z M17.5 2 22 6.5 17.5 11 13 6.5z M3 14h7v7H3z M14 14h7v7h-7z",
  access: "M12 3 4 6v5q0 6 8 10 8-4 8-10V6z M9 11l2 2 4-4",
  analytics: "M4 20h16M6 16v-4m6 4V4m6 12V8",
};

function NavigationLinks({ activeGuildId, items }: NavigationProps): JSX.Element {
  const pathname = usePathname();
  return (
    <>
      {items.map((item) => {
        const href = `/server/${activeGuildId}/${item.path}` as const;
        const active = pathname === href || pathname.startsWith(href + "/");
        return (
          <Link href={href} key={item.key} aria-current={active ? "page" : undefined} className="server-link">
            <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24">
              <path d={paths[item.key]} />
            </svg>
            {item.label}
          </Link>
        );
      })}
    </>
  );
}

export function MobileBottomNav(props: NavigationProps): JSX.Element {
  return <nav className="mobile-bottom-nav" aria-label="Mobile navigation"><NavigationLinks {...props} /></nav>;
}

export function ServerNavigation(props: NavigationProps): JSX.Element {
  return <nav className="sidebar-nav" aria-label="Server navigation"><NavigationLinks {...props} /></nav>;
}
