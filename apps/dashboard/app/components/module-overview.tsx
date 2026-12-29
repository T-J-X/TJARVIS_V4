import Link from "next/link";
import { catalogueClassLabel, ModuleIdentity } from "@/app/components/module-card";
import { displayStatus } from "@/app/components/module-health-badge";
import type { ModuleListing } from "@/app/lib/dashboard-data";
import type { inspectModuleExample } from "@/app/lib/module-inspection";

interface ModuleOverviewProps {
  guildId: string;
  module: ModuleListing;
  access: ReturnType<typeof inspectModuleExample>["access"];
}

export function ModuleOverview({ guildId, module, access }: ModuleOverviewProps): JSX.Element {
  const { status, launchStatus, featureCount } = module;
  const roadmap = launchStatus === "Roadmap";
  const activation = typeof status?.enabled === "boolean" ? (status.enabled ? "Enabled" : "Disabled") : "No status";
  return (
    <>
      <div className="inspector-navigation">
        <Link href={`/server/${guildId}/modules`} prefetch={false}>
          <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24">
            <path d="M20 12H4m6-6-6 6 6 6" />
          </svg>
          Back to modules
        </Link>
        {!roadmap && status ? (
          <span>Updated <time dateTime={status.lastUpdated}>{new Date(status.lastUpdated).toLocaleString("en-US", {
            dateStyle: "medium", timeStyle: "short", timeZone: "UTC",
          })} UTC</time></span>
        ) : null}
      </div>
      <section className="module-card inspector-head" data-state={displayStatus(module)} aria-labelledby="module-title">
        <ModuleIdentity module={module} />
        <h1 id="module-title">{module.name}<span className="sr-only"> module</span></h1>
        <p className="module-summary">{module.summary}</p>
        {!roadmap ? (
          <dl className="inspector-facts">
            <div><dt>Activation</dt><dd data-activation={activation}>{activation}</dd></div>
            <div><dt>Preview access</dt><dd data-access={access}>{access ?? "Unavailable"}</dd></div>
            <div><dt>Catalogue class</dt><dd>{catalogueClassLabel(module)}</dd></div>
            <div><dt>Features</dt><dd>{featureCount}</dd></div>
          </dl>
        ) : null}
      </section>
    </>
  );
}
