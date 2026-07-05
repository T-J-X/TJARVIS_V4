import type { ReactNode } from "react";

interface TabletSplitPanelProps {
  primary: ReactNode;
  secondary: ReactNode;
}

export function TabletSplitPanel({ primary, secondary }: TabletSplitPanelProps): JSX.Element {
  return (
    <section className="tablet-split-panel">
      <div className="tablet-pane" aria-label="Primary panel">
        {primary}
      </div>
      <div className="tablet-pane" aria-label="Secondary panel">
        {secondary}
      </div>
    </section>
  );
}
