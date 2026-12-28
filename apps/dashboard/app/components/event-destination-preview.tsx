"use client";

import { DestinationPreview, type DestinationProps } from "@/app/components/destination-preview";

export function EventDestinationPreview({ destinations }: DestinationProps): JSX.Element {
  return (
    <DestinationPreview
      destinations={destinations}
      title="Event destination example"
      noAlias="No event alias points to"
      footnote="This example cannot verify permissions or delivery."
    />
  );
}
