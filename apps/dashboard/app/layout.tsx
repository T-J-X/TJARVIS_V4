import type { ReactNode } from "react";
import "./globals.css";
import "./catalogue.css";

export const metadata = {
  title: "TJARVIS",
  description: "TJARVIS dashboard scaffold",
};

export default function RootLayout({ children }: { children: ReactNode }): JSX.Element {
  return (
    <html lang="en">
      <body className="dashboard-root">{children}</body>
    </html>
  );
}
