const assert = require("node:assert/strict");

// The native picker remains the interactive control. Its visible label must
// match the current option and fit even when a long alias wraps to two lines.
async function checkDestinationLabel(control) {
  const matches = await control.evaluate(select => {
    const display = select.nextElementSibling;
    const label = display?.querySelector("bdi");
    if (!label || display.getAttribute("aria-hidden") !== "true") return false;
    const picker = select.getBoundingClientRect();
    const value = display.getBoundingClientRect();
    const text = label.getBoundingClientRect();
    return label.textContent === select.selectedOptions[0]?.label &&
      text.width > 0 && text.height > 0 && label.scrollWidth <= label.clientWidth + 1 &&
      label.scrollHeight <= label.clientHeight + 1 &&
      text.left >= value.left && text.right <= value.right &&
      text.top >= value.top && text.bottom <= value.bottom &&
      picker.width >= 44 && picker.height >= 44 &&
      ["left", "right", "top", "bottom"].every(edge => Math.abs(picker[edge] - value[edge]) <= 1);
  });
  assert.ok(matches, "Destination label must match and fit inside its native picker.");
}

module.exports = { checkDestinationLabel };
