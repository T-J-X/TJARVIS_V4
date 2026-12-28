import type { DashboardContext } from "./dashboard-data";
import { destinationExample } from "./destination-example";

export function translationDestinations(context: DashboardContext, moduleId: string) {
  return moduleId === "translations-and-language-mesh" ? destinationExample(context, moduleId) : undefined;
}
