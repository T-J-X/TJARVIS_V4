interface PublishBarProps {
  message: string;
  publishedAt?: string;
}

export function PublishBar({ message, publishedAt }: PublishBarProps): JSX.Element {
  return (
    <section className="publish-bar app-card">
      <p className="text-sm">{message}</p>
      {publishedAt ? <p className="text-xs text-slate-300">Last publish: {publishedAt}</p> : null}
    </section>
  );
}
