import type { DashboardContext } from "./dashboard-data";
import { destinationExample } from "./destination-example";

export function eventDestinations(context: DashboardContext, moduleId: string) {
  return moduleId === "events" ? destinationExample(context, moduleId) : undefined;
}
