import { notFound } from "next/navigation";
import { getGuildContext, type DashboardContext } from "@/app/lib/dashboard-data";

// Layouts and pages can render independently. Check the route in both.
// This resolves synthetic fixtures only. Real access is owned by the API.
export function requireGuildContext(guildId: string): DashboardContext {
  const context = getGuildContext(guildId);
  if (!context) notFound();
  return context;
}
