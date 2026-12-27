import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";

/** Opens the app as the admin of the tenant that serve.sh made for this run. */
export async function signIn(page: Page) {
  const token = readFileSync("verify/.token", "utf8").trim();
  await page.goto("/");
  await page.getByLabel("Access token").fill(token);
  await page.getByRole("button", { name: "Sign in" }).click();
}
