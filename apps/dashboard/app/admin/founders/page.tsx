import { getGuildFounderUsers } from "@/app/lib/dashboard-data";

export default function FounderAdminPage(): JSX.Element {
  const founders = getGuildFounderUsers("guild-1111");

  return (
    <main className="mx-auto max-w-3xl p-6">
      <section className="app-card">
        <h1 className="section-title">Founder controls</h1>
        <p className="section-subtitle">Static founder roster and entitlement ownership placeholders.</p>
      </section>

      <section className="app-card">
        <h2 className="section-title">Founders</h2>
        <div className="mt-3 overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead>
              <tr>
                <th>Guild</th>
                <th>User</th>
                <th>Discord User ID</th>
                <th>Granted at</th>
              </tr>
            </thead>
            <tbody>
              {founders.map((founder) => (
                <tr key={founder.userId}>
                  <td>guild-1111</td>
                  <td>{founder.username}</td>
                  <td>{founder.discordUserId}</td>
                  <td>{founder.grantedAt}</td>
                </tr>
              ))}
              {founders.length === 0 ? (
                <tr>
                  <td colSpan={4} className="text-slate-300">
                    No founder entitlements are currently configured.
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
