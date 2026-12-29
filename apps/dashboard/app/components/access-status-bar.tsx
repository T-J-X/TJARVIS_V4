import type { GuildSummary } from "@/app/lib/dashboard-data";
import styles from "./server-access.module.css";

type ServerHealth = Pick<GuildSummary, "accessTier" | "founderAccess" | "healthSummary" | "onlineMembers" | "syncedChannels">;

const tierNames = { founder: "Founder", lifetime: "Lifetime", pro: "Pro", trial: "Trial" };

export function AccessStatusBar({ guild }: { guild: ServerHealth }): JSX.Element {
  const { accessTier, founderAccess, healthSummary, onlineMembers, syncedChannels } = guild;
  const inHeader = founderAccess.isFounder && founderAccess.isActive && founderAccess.label;
  return (
    <section className={`app-card access-status ${styles.health}`} aria-label="Server health">
      <div className={styles.healthTitle}>
        <h2>Server health</h2>
        {!inHeader && <span><span className="sr-only">Preview tier </span>{tierNames[accessTier]}</span>}
      </div>
      <p>{healthSummary}</p>
      <dl>
        <div><dt>Online members</dt><dd>{onlineMembers}</dd></div>
        <div><dt>Synced channels</dt><dd>{syncedChannels}</dd></div>
      </dl>
    </section>
  );
}
