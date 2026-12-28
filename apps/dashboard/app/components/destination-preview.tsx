"use client";

import { useState } from "react";
import { DiscordObjectSelect } from "@/app/components/discord-object-select";
import type { destinationExample } from "@/app/lib/destination-example";

export type DestinationProps = { destinations: NonNullable<ReturnType<typeof destinationExample>> };

// The server supplies unique display labels only. These local form values
// are never Discord identifiers, draft fields or delivery instructions.
function options(names: string[]) {
  return names.map((name) => ({ id: name, name }));
}

export function DestinationPreview({
  destinations,
  title,
  noAlias,
  footnote,
}: DestinationProps & { title: string; noAlias: string; footnote: string }): JSX.Element {
  const [channel, setChannel] = useState("");
  const [alias, setAlias] = useState("");
  const target = destinations.channels.find((item) => item.name === channel);
  const aliases = target?.aliases ?? destinations.aliases;
  const selected = target?.aliases.includes(alias) ? alias : "";

  function chooseChannel(name: string) {
    setChannel(name);
    setAlias("");
  }

  return (
    <div className="-mx-2 min-w-0 space-y-3 border-t border-slate-700 pt-4 text-sm text-slate-300 sm:mx-0">
      <div>
        <h3 className="font-semibold text-slate-100">{title}</h3>
        <p className="mt-1">Try a sample channel to see which webhook aliases point to it. Nothing is saved or sent.</p>
      </div>
      <div className="grid min-w-0 gap-3 lg:grid-cols-2">
        <DiscordObjectSelect
          label="Target channel"
          options={options(destinations.channels.map(({ name }) => name))}
          selectedId={target?.name ?? ""}
          onSelectionChange={chooseChannel}
        />
        <DiscordObjectSelect
          label="Webhook alias"
          options={options(aliases)}
          disabled={!target || aliases.length === 0}
          selectedId={selected}
          onSelectionChange={setAlias}
        />
      </div>
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 rounded-lg bg-slate-950/60 px-[10px] py-3 sm:px-3 sm:py-2">
        <p role="status" aria-live="polite" aria-atomic="true" className="min-w-0 flex-1 basis-48 break-words">
          {!target ? "Choose a channel to narrow the list." : selected ? (
            <><bdi className="font-medium text-cyan-200">{selected}</bdi> points to <bdi>{target.name}</bdi>.</>
          ) : aliases.length === 0 ? (
            <>{noAlias} <bdi>{target.name}</bdi>. Try another channel.</>
          ) : (
            <>Choose an alias for <bdi>{target.name}</bdi>.</>
          )}
        </p>
        <button
          type="button"
          className="min-h-11 break-words px-1 font-medium text-cyan-200 underline underline-offset-4"
          onClick={() => chooseChannel("")}
        >
          Reset selection
        </button>
      </div>
      <p className="text-amber-200">{footnote}</p>
    </div>
  );
}
