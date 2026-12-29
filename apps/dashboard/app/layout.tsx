import type { ReactNode } from "react";
import "./globals.css";
import "./catalogue.css";
import "./inspector.css";

export const metadata = {
  title: "TJARVIS",
  description: "Explore TJARVIS server modules, access and setup in a read-only preview.",
};

export default function RootLayout({ children }: { children: ReactNode }): JSX.Element {
  return (
    <html lang="en">
      <body className="dashboard-root">{children}</body>
    </html>
  );
}
