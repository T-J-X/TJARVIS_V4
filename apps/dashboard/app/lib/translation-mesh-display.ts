import type { MeshDestination, MeshSource } from "./translation-mesh-example";
import type { RouteChannel, RouteOptions } from "./translation-route-example";

export type MeshDisplay = { source: RouteChannel; target: RouteChannel; listed: boolean };

// A read-only projection of the checked server example. A route result
// supplies only a language direction, never a test result for the mesh.
export function meshDisplay(
  options: RouteOptions | undefined,
  source: MeshSource,
  routes: MeshDestination[],
  route: MeshDestination,
): MeshDisplay | undefined {
  if (!options || (routes !== source.original && routes !== source.retry) ||
      !routes.includes(route) || route.state !== "candidate" || !route.channel ||
      source.code === route.code || source.channel === route.channel) return undefined;

  function match(endpoint: MeshSource | MeshDestination) {
    const rows = options?.channels.filter(item => item.code === endpoint.code);
    const item = rows?.length === 1 ? rows[0] : undefined;
    return item && item.channel === endpoint.channel && item.language === endpoint.language ? item : undefined;
  }
  const from = match(source);
  const to = match(route);
  if (!from || !to) return undefined;
  const pairs = options.directions.filter(item => item.source === from.code && item.target === to.code);
  if (pairs.length !== 1) return undefined;
  const { status } = pairs[0];
  if (status !== "listed" && status !== "recorded" && status !== "unlisted") return undefined;
  const listed = status !== "unlisted";
  return {
    source: { ...from, alias: null },
    target: { ...to, alias: listed ? to.alias : null },
    listed,
  };
}
