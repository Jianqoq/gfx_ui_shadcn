import assert from "node:assert/strict";

export async function assertTrigger(page, trigger, popup = null) {
  const actual = await page.getByTestId(trigger).evaluate(node => {
    const controls = node.getAttribute("aria-controls");
    return {
      hasPopup: node.getAttribute("aria-haspopup"),
      expanded: node.getAttribute("aria-expanded"),
      hasControls: controls !== null,
      target: controls === null ? null : node.ownerDocument.getElementById(controls)?.dataset.testid,
    };
  });
  assert.deepEqual(actual, {
    hasPopup: "dialog",
    expanded: String(popup !== null),
    hasControls: popup !== null,
    target: popup,
  }, trigger);
}
