interface ErrorStateProps {
  title: string;
  detail: string;
}

export function ErrorState({ title, detail }: ErrorStateProps): JSX.Element {
  return (
    <section className="app-card app-error-state">
      <h2 className="section-title">{title}</h2>
      <p className="section-subtitle">{detail}</p>
    </section>
  );
}
