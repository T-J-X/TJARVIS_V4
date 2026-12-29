"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

const id = "events";

test("the five studio views contain only the sample's display text and agree on the UTC calendar", () => {
  const { first, eventStudioExample } = sample();
  const title = "Paper plane workshop";
  const date = new Intl.DateTimeFormat("en-GB", {
    timeZone: "UTC", weekday: "short", day: "numeric", month: "short", year: "numeric",
  }).format(Date.UTC(2027, 1, 13)).replace(",", "");
  // Independent displayed times. The illustration does not calculate a reminder offset.
  const starts = "18:00 UTC";
  const result = eventStudioExample(first, id);
  assert.deepEqual(result, {
    channelName: "#announcements",
    views: [
      {
        value: "card", label: "Event card", title, detail: "Fold a glider and compare flight times.",
        fields: [["Date", date], ["Starts", starts]],
      },
      {
        value: "channel", label: "Channel line", title: [title, date, starts].join(" · "),
        detail: "", fields: [],
      },
      {
        value: "signup", label: "Signups", title: "Signup responses", detail: title,
        fields: [["Going", "8"], ["Maybe", "3"], ["Declined", "1"], ["Waitlisted", "2"]],
      },
      {
        value: "waitlist", label: "Waitlist", title: "Workshop waitlist",
        detail: "This example assigns no seats or queue positions.",
        fields: [["Event", title], ["Waitlisted", "2"]],
      },
      {
        value: "reminder", label: "Reminder", title: "Workshop reminder",
        detail: title + " starts at " + starts + ".", fields: [["Date", date], ["Reminder", "17:45 UTC"]],
      },
    ],
  });
  const text = JSON.stringify(result);
  const { roles, channels, webhookAliases } = first.objects;
  for (const row of [first.guild, ...roles, ...channels, ...webhookAliases]) {
    assert.ok(!text.includes(row.id));
  }
  for (const alias of webhookAliases) assert.ok(!text.includes(alias.name));
  assert.doesNotMatch(text, /https?:\/\/|www\./i);
});

test("only the original Events fixture can supply the example", () => {
  const { first, second, eventStudioExample } = sample();
  assert.ok(eventStudioExample(first, id));
  for (const other of ["", "*", "Events", "events ", "constructor", "translations-and-language-mesh"]) {
    assert.equal(eventStudioExample(first, other), undefined);
  }
  for (const context of [undefined, null, {}, second, { ...first, guild: { ...second.guild, id: first.guild.id } }]) {
    assert.equal(eventStudioExample(context, id), undefined);
  }
  for (const key of ["guild", "objects", "modules", "moduleHealth", "setup"]) {
    for (const value of [undefined, second[key], structuredClone(first[key])]) {
      assert.equal(eventStudioExample({ ...first, [key]: value }, id), undefined);
    }
  }
});

// Change one fact at a time in the genuine fixture, preserving collection identity.
function withhold(read, cases) {
  const expected = read();
  assert.ok(expected);
  for (const [object, key, value] of cases) {
    const original = object[key];
    object[key] = value;
    assert.equal(read(), undefined, key);
    object[key] = original;
  }
  assert.deepEqual(read(), expected);
}

test("the setup, unique launch card and current Events status must still agree", () => {
  const { first, second, eventStudioExample } = sample();
  const card = first.modules.find(item => item.moduleId === id);
  const read = () => eventStudioExample(first, id);
  withhold(read, [
    [first.guild, "id", "*"], [first.setup, "guildId", second.guild.id],
    [first.objects, "guildId", second.guild.id], [first.setup, "placeholder", false],
    [card, "launchStatus", "Roadmap"], [card, "status", undefined],
    [card.status, "state", "disabled"], [card.status, "healthState", "needs_setup"],
    [card.status, "hasWarnings", true], [first.moduleHealth, id, undefined],
    [first.moduleHealth[id], "moduleId", "other"], [first.moduleHealth[id], "state", "sync_required"],
  ]);
  first.modules.push({ ...card });
  assert.equal(read(), undefined);
});

test("discovery and a global fallback cannot substitute for the sample's exact alias and channel", () => {
  const { first, eventDestinations, eventStudioExample } = sample();
  const { channels, webhookAliases } = first.objects;
  const target = channels.find(row => row.name === "#announcements");
  const other = channels.find(row => row.name === "#alerts");
  const primary = webhookAliases.find(row => row.name === "primary-events");
  const fallback = webhookAliases.find(row => row.name === "global-fallback");
  const read = () => eventStudioExample(first, id);
  withhold(read, [
    [primary, "enabled", false], [primary, "name", "renamed"], [target, "name", "#elsewhere"],
    [target, "name", other.name], [primary, "targetChannelId", "unresolved"],
    [primary, "channelScope", null], [primary, "moduleScope", ["other"]],
    [primary, "moduleScope", [id, "*"]], [primary, "id", fallback.id],
  ]);

  primary.channelScope = [other.id];
  assert.ok(eventDestinations(first, id).aliases.includes(primary.name));
  assert.equal(read(), undefined);
  primary.targetChannelId = other.id;
  fallback.targetChannelId = target.id;
  const picker = eventDestinations(first, id);
  assert.deepEqual(picker.channels.find(row => row.name === target.name).aliases, [fallback.name]);
  assert.deepEqual(picker.channels.find(row => row.name === other.name).aliases, [primary.name]);
  assert.equal(read(), undefined);
});

test("changing a picker result or a nested view cannot affect another view, read or server", () => {
  const { first, second, eventDestinations, eventStudioExample } = sample();
  const result = eventStudioExample(first, id);
  const expected = structuredClone(result);
  const picker = eventDestinations(first, id);
  picker.channels.find(row => row.name === result.channelName).aliases.length = 0;
  result.views[2].fields[3][1] = "changed";
  assert.deepEqual(result.views[3], expected.views[3]);
  result.views.reverse();
  assert.equal(eventStudioExample(second, id), undefined);
  assert.deepEqual(eventStudioExample(first, id), expected);

  const fresh = sample();
  assert.equal(fresh.eventStudioExample(first, id), undefined);
  assert.equal(eventStudioExample(fresh.first, id), undefined);
  assert.deepEqual(fresh.eventStudioExample(fresh.first, id), expected);
});
