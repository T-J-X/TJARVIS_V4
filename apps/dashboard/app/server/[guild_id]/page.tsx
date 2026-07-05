import Link from "next/link";

export default function ServerHomePage({ params }: { params: { guild_id: string } }): JSX.Element {
  return (
    <main className="app-card">
      <h1 className="section-title">Server overview</h1>
      <p className="section-subtitle">No content on this landing view yet.</p>
      <Link href={`/server/${params.guild_id}/setup`} className="inline-block text-sm text-cyan-200 underline">
        Open setup
      </Link>
    </main>
  );
}
