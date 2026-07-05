interface EmptyStateProps {
  title: string;
  detail: string;
}

export function EmptyState({ title, detail }: EmptyStateProps): JSX.Element {
  return (
    <section className="app-card app-empty-state">
      <h2 className="section-title">{title}</h2>
      <p className="section-subtitle">{detail}</p>
    </section>
  );
}
