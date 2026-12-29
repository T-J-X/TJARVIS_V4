import Link from "next/link";
import { AccessStatusBar } from "@/app/components/access-status-bar";
import { catalogueClassLabel } from "@/app/components/module-card";
import { ModuleSymbol } from "@/app/components/module-symbol";
import { PermissionHealthPanel } from "@/app/components/permission-health-panel";
import type { DashboardContext } from "@/app/lib/dashboard-data";
import { serverAccessExample } from "@/app/lib/module-inspection";
import styles from "./server-access.module.css";

function Arrow() {
  return (
    <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24">
      <path d="M5 12h14m-6-6 6 6-6 6" />
    </svg>
  );
}

export function ServerAccess({ context }: { context: DashboardContext }) {
  const { guild } = context;
  const summary = serverAccessExample(context);
  const permissions = summary?.permissions;
  const base = `/server/${guild.id}` as const;

  return (
    <div className={styles.overview}>
      <header className={styles.heading}>
        <h1>Server access</h1>
        <p>Compare module access and permissions for {guild.name}.</p>
      </header>
      <div className={styles.layout}>
        <section className={styles.decisions} aria-labelledby="access-modules">
          <h2 id="access-modules">Module access</h2>
          {summary?.rows.length ? (
            <>
              <dl className={styles.counts}>
                <div><dt>Included</dt><dd>{summary.included}</dd></div>
                <div><dt>Locked</dt><dd>{summary.locked}</dd></div>
                <div><dt>No data</dt><dd>{summary.unavailable}</dd></div>
              </dl>
              <ul className={styles.rows}>
                {summary.rows.map(row => (
                  <li key={row.moduleId}>
                    <Link href={`${base}/modules/${row.moduleId}`} prefetch={false} className={styles.row}
                      aria-labelledby={`inspect-${row.moduleId}`} aria-describedby={`state-${row.moduleId} access-${row.moduleId}`}>
                      <span className="module-category" data-category={row.category}>
                        <ModuleSymbol id={row.moduleId} />
                      </span>
                      <span className={styles.moduleName} id={`inspect-${row.moduleId}`}>
                        <span className="sr-only">Inspect </span>{row.name}
                      </span>
                      <span className={styles.state} id={`state-${row.moduleId}`}>
                        <span>{catalogueClassLabel(row)}</span>
                        <span data-enabled={row.enabled}>{row.enabled ? "Enabled" : "Disabled"}</span>
                      </span>
                      <span id={`access-${row.moduleId}`} data-access={row.access} className={styles.badge}>
                        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
                          <path d={row.access === "Locked" ? "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 15v2" : "m5 12 5 5L20 7"} />
                        </svg>
                        {row.access}
                      </span>
                      <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24"><path d="m9 6 6 6-6 6" /></svg>
                    </Link>
                  </li>
                ))}
              </ul>
              <p>Included modules still need setup and Discord permissions. Modules without access data are omitted.</p>
            </>
          ) : (
            <p>No module access data is available for this server. Browse the catalogue to see the modules.</p>
          )}
          <Link className={styles.action} href={`${base}/modules`} prefetch={false}>Browse modules <Arrow /></Link>
        </section>
        <div className={styles.side}>
          <AccessStatusBar guild={guild} />
          <section className={styles.permissions} aria-labelledby="access-permissions">
            <h2 id="access-permissions">Discord permissions</h2>
            {permissions?.checks.length ? (
              <>
                {permissions.publishReady === false && <p className={styles.blocked}>Publishing blocked</p>}
                <PermissionHealthPanel checks={permissions.checks} moduleName="Server" showLevels compact />
              </>
            ) : <p>Permissions unavailable for this server.</p>}
            <Link className={styles.action} href={`${base}/setup`} prefetch={false}>Review setup <Arrow /></Link>
          </section>
        </div>
      </div>
    </div>
  );
}
