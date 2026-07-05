export function LoadingState(): JSX.Element {
  return (
    <section className="app-card app-loading-state" aria-live="polite">
      <h2 className="section-title">Loading placeholder</h2>
      <p className="section-subtitle">Static state only; no asynchronous fetch in this scaffold.</p>
      <div className="mt-2 h-2 w-full animate-pulse rounded bg-slate-800" />
    </section>
  );
}
