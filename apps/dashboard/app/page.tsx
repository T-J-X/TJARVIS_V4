import Link from "next/link";

export default function HomePage(): JSX.Element {
  const guilds = ["guild-1111", "guild-2222"];

  return (
    <main className="mx-auto max-w-4xl p-6">
      <h1 className="text-3xl font-semibold text-slate-100">TJARVIS Dashboard Foundation</h1>
      <p className="mt-3 text-sm text-slate-300">Static scaffold pages for responsive dashboard shell and module navigation.</p>
      <section className="app-grid mt-6">
        <div className="app-card">
          <h2 className="section-title">Server flows</h2>
          <div className="mt-2 flex flex-col gap-2">
            {guilds.map((guildId) => (
              <Link key={guildId} href={`/server/${guildId}/setup`} className="text-sm text-cyan-300 underline">
                Open server workspace {guildId}
              </Link>
            ))}
          </div>
        </div>
        <div className="app-card">
          <h2 className="section-title">Foundation links</h2>
          <div className="mt-2 flex flex-col gap-2">
            <Link href="/account/billing" className="text-sm text-cyan-300 underline">Billing scaffold</Link>
            <Link href="/admin/founders" className="text-sm text-cyan-300 underline">Founder admin scaffold</Link>
            <Link href="/admin/grants" className="text-sm text-cyan-300 underline">Grants admin scaffold</Link>
          </div>
        </div>
      </section>
    </main>
  );
}
