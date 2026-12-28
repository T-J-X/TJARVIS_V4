"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { guildLinkItems } from "@/app/lib/dashboard-data";

interface NavigationProps {
  activeGuildId: string;
  items: typeof guildLinkItems;
}

const paths = {
  setup: "M5 5h14v14H5z M8 12l3 3 5-6",
  modules: "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
  access: "M12 3 4 6v5q0 6 8 10 8-4 8-10V6z M12 10v4",
  analytics: "M4 4v16h16 M8 15l4-5 3 2 5-7",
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
