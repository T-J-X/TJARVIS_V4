import type { ReactNode } from "react";
import { getGuildContext } from "@/app/lib/dashboard-data";
import { AppShell } from "@/app/components/app-shell";

interface ServerGuildLayoutProps {
  children: ReactNode;
  params: {
    guild_id: string;
  };
}

export default function ServerGuildLayout({ children, params }: ServerGuildLayoutProps): JSX.Element {
  const context = getGuildContext(params.guild_id);

  return (
    <AppShell activeGuildId={context.guild.id} title={`${context.guild.name} · Dashboard`}>
      {children}
    </AppShell>
  );
}
