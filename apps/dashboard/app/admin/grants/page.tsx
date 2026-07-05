import { getGuildFounderGrants } from "@/app/lib/dashboard-data";

export default function GrantsAdminPage(): JSX.Element {
  const grants = getGuildFounderGrants("guild-1111");

  return (
    <main className="mx-auto max-w-3xl p-6">
      <section className="app-card">
        <h1 className="section-title">Admin grants</h1>
        <p className="section-subtitle">Static grant placeholders for founder-level entitlement overrides.</p>
      </section>

      <section className="app-card">
        <h2 className="section-title">Grant matrix (static)</h2>
        <div className="mt-3 overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead>
              <tr>
                <th>Guild</th>
                <th>Module</th>
                <th>Entitlement type</th>
                <th>Source</th>
                <th>State</th>
                <th>Note</th>
              </tr>
            </thead>
            <tbody>
              {grants.map((grant) => (
                <tr key={`${grant.guildId}-${grant.moduleId}-${grant.entitlementType}`}>
                  <td>{grant.guildId}</td>
                  <td>{grant.moduleId}</td>
                  <td>{grant.entitlementType}</td>
                  <td>{grant.source}</td>
                  <td>{grant.state}</td>
                  <td>{grant.note}</td>
                </tr>
              ))}
              {grants.length === 0 ? (
                <tr>
                  <td colSpan={6} className="text-slate-300">
                    No static grants configured for this scaffold.
                  </td>
                </tr>
              ) : null}
            </tbody>
          </table>
        </div>
      </section>
    </main>
  );
}
