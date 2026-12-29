"use client";

import { useState } from "react";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";

// Display names are scoped and checked before the sample reaches this picker.
// Selecting a label never changes the viewer or the permission snapshot.
export function RoleSelect({ roleNames }: { roleNames: string[] }): JSX.Element {
  const [name, setName] = useState("");
  return (
    <DiscordObjectSelect
      label="Required role"
      options={roleNames.map(label => ({ id: label, name: label }))}
      selectedId={name}
      onSelectionChange={setName}
    />
  );
}
