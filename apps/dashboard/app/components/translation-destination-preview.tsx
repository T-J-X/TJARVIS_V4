"use client";

import { DestinationPreview, type DestinationProps } from "@/app/components/destination-preview";

export function TranslationDestinationPreview({ destinations }: DestinationProps): JSX.Element {
  return (
    <DestinationPreview
      destinations={destinations}
      title="Translation destination"
      noAlias="No translation alias points to"
      footnote="Automatic mirroring requires Message Content Intent. This example cannot confirm it."
    />
  );
}
