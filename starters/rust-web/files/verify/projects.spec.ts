import { expect, test } from "@playwright/test";
import { signIn } from "./sign-in";

// A flow runs for years: never type a date that will pass, work it out from today.
test("projects: create, refuse a second one, rename, archive", async ({ page }, info) => {
  await signIn(page);
  await expect(page.getByText("No projects yet")).toBeVisible();
  await page.screenshot({ path: info.outputPath("empty.png") });

  const press = (name: string) => page.getByRole("button", { name }).click();
  await press("New project");
  await press("Create project");
  await expect(page.getByText("Use 1 to 120 characters.")).toBeVisible();
  await page.screenshot({ path: info.outputPath("field-error.png") });

  await page.getByLabel("Name").fill("Atrium");
  await press("Create project");
  await expect(page.getByRole("listitem")).toContainText("Atrium");

  await press("New project");
  await page.getByLabel("Name").fill("Atrium");
  await press("Create project");
  await expect(page.getByRole("alert")).toBeVisible();
  await page.screenshot({ path: info.outputPath("conflict.png") });
  await press("Cancel");

  await press("Rename");
  await page.getByLabel("Name").fill("Lobby");
  await press("Save name");
  await press("Archive");
  await expect(page.getByRole("listitem")).toContainText("Archived");

  await page.reload();
  await expect(page.getByRole("listitem")).toContainText("Lobby");
  await expect(page.getByRole("button", { name: "Rename" })).toHaveCount(0);
  await page.screenshot({ path: info.outputPath("archived.png") });
});
