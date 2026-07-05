import type { AuditLogRecord } from "@/app/lib/dashboard-data";

interface AuditLogTableProps {
  logs: AuditLogRecord[];
}

export function AuditLogTable({ logs }: AuditLogTableProps): JSX.Element {
  return (
    <section className="app-card">
      <h2 className="section-title">Audit log (placeholder)</h2>
      <div className="audit-table-wrap">
        <table className="w-full text-left text-sm">
          <thead>
            <tr>
              <th>Time</th>
              <th>Actor</th>
              <th>Action</th>
              <th>Target</th>
              <th>Details</th>
            </tr>
          </thead>
          <tbody>
            {logs.map((log) => (
              <tr key={log.id}>
                <td>{log.at}</td>
                <td>{log.actor}</td>
                <td>{log.action}</td>
                <td>{log.target}</td>
                <td>{log.details}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
