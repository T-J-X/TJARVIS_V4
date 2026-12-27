import Link from "next/link";

// No trusted platform administrator decision is available in this preview.
// Do not load a roster or grants while that authority is unresolved.
export default function AdministrationUnavailable(): JSX.Element {
  return (
    <main className="mx-auto max-w-3xl p-6">
      <section className="app-card">
        <h1 className="section-title">Administration unavailable</h1>
        <p className="section-subtitle">This preview cannot verify platform administrator access.</p>
        <Link href="/" prefetch={false} className="nav-link mt-4 inline-flex min-h-11 items-center">
          Back to servers
        </Link>
      </section>
    </main>
  );
}
