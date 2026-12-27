import type { ReactNode } from "react";
import { requireGuildContext } from "@/app/lib/server-context";
import { AppShell } from "@/app/components/app-shell";

interface ServerGuildLayoutProps {
  children: ReactNode;
  params: {
    guild_id: string;
  };
}

export default function ServerGuildLayout({ children, params }: ServerGuildLayoutProps): JSX.Element {
  const context = requireGuildContext(params.guild_id);

  return (
    <AppShell guild={context.guild} title={`${context.guild.name} · Dashboard`}>
      {children}
    </AppShell>
  );
}
