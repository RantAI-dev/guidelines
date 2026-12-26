// An example flow: copy to verify/<feature>.spec.ts and replace the steps. One file per feature on
// the map. A step that checks a spec example names it, so scripts/spec.sh trace can find it.
import { expect, test } from "@playwright/test";

test("save-draft E1: a pause in typing saves the draft", async ({ page }, testInfo) => {
  await page.goto("/");
  await expect(page.getByRole("textbox", { name: "Message" })).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath("empty.png") });

  await page.getByRole("textbox", { name: "Message" }).fill("On my way");
  // Wait for what the user would see. Never for a fixed time.
  await expect(page.getByRole("status")).toHaveText("Draft saved");
  await page.screenshot({ path: testInfo.outputPath("saved.png") });

  // One side effect a user could not fake: the text is still there after a reload.
  await page.reload();
  await expect(page.getByRole("textbox", { name: "Message" })).toHaveValue("On my way");
});

test("save-draft E4: only spaces leaves no draft", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("textbox", { name: "Message" }).fill("   ");
  await expect(page.getByRole("status")).toHaveText("Nothing to save");
  await page.reload();
  await expect(page.getByRole("textbox", { name: "Message" })).toHaveValue("");
});
