import { operationsGuildId, type DashboardContext } from "./dashboard-data";
import { exampleTargets } from "./example-targets";

const sample = {
  guildId: operationsGuildId,
  moduleId: "verification-and-anti-raid",
  channelId: "c-1",
  roleId: "r-3",
} as const;

export function verificationExample(context: DashboardContext, moduleId: string) {
  const targets = exampleTargets(context, moduleId, sample);
  if (!targets?.roleName) return undefined;
  return { roleName: targets.roleName, channelName: targets.channelName };
}
