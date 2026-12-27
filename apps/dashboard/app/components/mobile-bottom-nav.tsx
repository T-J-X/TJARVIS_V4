"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { guildLinkItems } from "@/app/lib/dashboard-data";

interface MobileBottomNavProps {
  activeGuildId: string;
  items: typeof guildLinkItems;
}

export function MobileBottomNav({ activeGuildId, items }: MobileBottomNavProps): JSX.Element {
  const pathname = usePathname();
  const segment = pathname.split("/").filter(Boolean);
  let activePath = segment[segment.length - 1] ?? "setup";

  if (segment.includes("modules")) {
    activePath = "modules";
  }

  return (
    <nav className="mobile-bottom-nav" aria-label="Mobile navigation">
      {items.map((item) => {
        const active = item.path === activePath;
        return (
          <Link
            href={`/server/${activeGuildId}/${item.path}`}
            key={item.key}
            aria-current={active ? "page" : undefined}
            className={`mobile-bottom-link ${active ? "active" : ""}`}
          >
            {item.label}
          </Link>
        );
      })}
    </nav>
  );
}
