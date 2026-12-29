import Link from "next/link";
import type { ReactNode } from "react";
import type { ModuleListing } from "@/app/lib/dashboard-data";
import { displayStatus, ModuleHealthBadge } from "@/app/components/module-health-badge";
import { ModuleSymbol } from "@/app/components/module-symbol";

interface ModuleCardProps {
  module: ModuleListing;
  guildId: string;
  locked?: boolean;
  children?: ReactNode;
}

export function catalogueClassLabel({ launchStatus, pricingClass }: Pick<ModuleListing, "launchStatus" | "pricingClass">): string {
  if (launchStatus !== "Launch") return "";
  return pricingClass === "Pro" ? "Paid · Pro" : pricingClass;
}

export function ModuleIdentity({ module }: { module: ModuleListing }): JSX.Element {
  const { status, category } = module;
  const label = displayStatus(module);
  const roadmap = label === "Roadmap";
  return (
    <header className="module-card-header">
      <span className="module-category" data-category={category}>
        <ModuleSymbol id={module.moduleId} />
        {roadmap ? "Planned" : category}
      </span>
      {status && !roadmap ? (
        <ModuleHealthBadge {...status} />
      ) : (
        <span className="module-status-badge module-status-neutral">{label}</span>
      )}
    </header>
  );
}

export function ModuleCard({ module, guildId, locked, children }: ModuleCardProps): JSX.Element {
  const { name, featureCount, pricingClass } = module;
  const label = displayStatus(module);
  const roadmap = label === "Roadmap";
  return (
    <article className="module-card" data-state={label}>
      <ModuleIdentity module={module} />
      <div className="module-intro">
        <h2>{name}</h2>
        <p className="module-summary">{module.summary}</p>
      </div>
      {children}
      {locked && !roadmap ? (
        <p className="module-lock">
          <svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24">
            <path d="M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 15v2" />
          </svg>
          Locked in this preview
        </p>
      ) : null}
      <footer>
        <div className="module-meta">
          {!roadmap ? (
            <span className="module-class" data-class={pricingClass}>
              <span className="sr-only">Catalogue class </span>
              {catalogueClassLabel(module)}
            </span>
          ) : null}
          <span>{featureCount} {featureCount === 1 ? "feature" : "features"}</span>
        </div>
        {!roadmap ? (
          <Link href={`/server/${guildId}/modules/${module.moduleId}`} aria-label={`Inspect ${name}`} prefetch={false}>
            Inspect
            <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24">
              <path d="M4 12h15m-6-6 6 6-6 6" />
            </svg>
          </Link>
        ) : null}
      </footer>
    </article>
  );
}
