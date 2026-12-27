import Link from "next/link";
import { guilds } from "@/app/lib/dashboard-data";

export default function HomePage(): JSX.Element {
  return (
    <main className="mx-auto max-w-4xl p-6">
      <h1 className="text-3xl font-semibold text-slate-100">TJARVIS Dashboard</h1>
      <p className="mt-3 text-sm text-slate-300">Select a server to explore its read-only dashboard preview.</p>
      <section className="app-grid mt-6">
        <div className="app-card">
          <h2 className="section-title">Your servers</h2>
          <div className="mt-2 flex flex-col gap-2">
            {guilds.map((guild) => (
              <Link key={guild.id} href={`/server/${guild.id}/setup`} className="nav-link flex min-h-11 items-center">
                {guild.name}
              </Link>
            ))}
          </div>
        </div>
        <div className="app-card">
          <h2 className="section-title">Account</h2>
          <Link prefetch={false} href="/account/billing" className="nav-link mt-2 inline-flex min-h-11 items-center">
            Billing preview
          </Link>
        </div>
      </section>
    </main>
  );
}
