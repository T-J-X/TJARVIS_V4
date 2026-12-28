const assert = require("node:assert/strict");

const suffix = "/modules/tickets-and-transcripts";
const { previewFlights, switchPreview } = require("./preview-flight.cjs");
const { ticketMarkers: forbidden } = require("./ticket-preview.cjs");

const ticketFlights = () => previewFlights(suffix, forbidden);

// Run immediately after the first checkTicketPreview. Exercise the same
// document in both directions using the real server chooser and Inspect links.
async function checkTicketSwitch(context) {
  const { page } = context;
  const preview = page.getByRole("region", { name: "Ticket panel preview", exact: true });
  const stage = preview.getByRole("combobox", { name: "Example stage", exact: true });
  const topic = preview.getByRole("combobox", { name: "Example topic", exact: true });
  const status = preview.getByRole("status");
  assert.equal(await stage.inputValue(), "summary");
  assert.equal(await topic.inputValue(), "access");
  await status.getByRole("heading", { name: "Closed ticket summary", exact: true }).waitFor();
  await status.getByText("Server access", { exact: true }).waitFor();
  await switchPreview(context, { suffix, forbidden, title: "Tickets & Transcripts", preview });
  await status.getByRole("heading", { name: "Get help", exact: true }).waitFor();
  await status.getByText("#general", { exact: true }).waitFor();
  assert.equal(await stage.inputValue(), "panel");
  assert.equal(await topic.inputValue(), "general");
  assert.deepEqual(await status.locator("dd").allTextContents(), ["General help", "Ask a question"]);
}

module.exports = { ticketFlights, checkTicketSwitch };
