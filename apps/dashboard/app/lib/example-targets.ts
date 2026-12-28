import { getGuildContext, type DashboardContext, type PlaceholderObject } from "./dashboard-data";

interface ExampleDraft {
  guildId: string;
  moduleId: string;
  channelId: string;
  roleId?: string;
}

function displayName(items: PlaceholderObject[], id: string): string | undefined {
  const matches = items.filter((item) => item.id === id);
  if (matches.length !== 1 || !matches[0].name?.trim()) return undefined;
  return matches[0].name;
}

// For disabled synthetic examples only. Never substitute these labels for
// synced targets, a permission decision or authorization to perform an action.
export function exampleTargets(context: DashboardContext, moduleId: string, draft: ExampleDraft) {
  const { guild, setup, objects, modules } = context;
  if (
    moduleId !== draft.moduleId || guild.id !== draft.guildId ||
    setup?.placeholder !== true || setup.guildId !== draft.guildId ||
    objects?.guildId !== draft.guildId
  ) return undefined;

  // Accept only this workspace's synthetic collection. A channel ID can
  // recur in another fixture and a copied guild label is no proof of origin.
  const source = getGuildContext(draft.guildId);
  if (objects !== source?.objects || setup !== source.setup || modules !== source.modules) return undefined;

  const cards = modules.filter((item) => item.moduleId === moduleId);
  if (cards.length !== 1 || cards[0].launchStatus !== "Launch" || cards[0].status?.state !== "disabled") {
    return undefined;
  }
  const channelName = displayName(objects.channels, draft.channelId);
  if (!channelName) return undefined;
  if (draft.roleId === undefined) return { channelName };
  const roleName = displayName(objects.roles, draft.roleId);
  if (!roleName) return undefined;
  return { channelName, roleName };
}
