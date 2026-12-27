import { expect, test } from "bun:test";
import { failure, page, renderPage } from "../../testing/render";
import { ProjectsPage } from "./ProjectsPage";

const atrium = {
  id: "0193b2c4-7a1e-7c3f-9d2a-5e8f1b6c4d90",
  name: "Atrium",
  isArchived: false,
  createdAt: "2026-11-11T08:30:00.000Z",
  updatedAt: "2026-11-11T08:30:00.000Z",
};

test("shows the projects, and only an open one can be changed", async () => {
  const archived = { ...atrium, id: "0193b2c4-0000-7c3f-9d2a-5e8f1b6c4d90", isArchived: true };
  const screen = renderPage(<ProjectsPage />, { "GET /v1/projects": page([atrium, archived]) });
  expect(await screen.findAllByText("Atrium")).toHaveLength(2);
  expect(screen.getAllByRole("button", { name: "Rename" })).toHaveLength(1);
  expect(screen.getByText("Archived")).toBeTruthy();
});

test("says how to start when there are none", async () => {
  const screen = renderPage(<ProjectsPage />, { "GET /v1/projects": page([]) });
  expect(await screen.findByText(/No projects yet/)).toBeTruthy();
});

test("creates a project from the form", async () => {
  const screen = renderPage(<ProjectsPage />, {
    "GET /v1/projects": page([]),
    "POST /v1/projects": { status: 201, body: atrium },
  });
  await screen.press("New project");
  await screen.fill("Name", "Atrium");
  await screen.press("Create project");
  expect(screen.sent("POST /v1/projects")).toEqual([{ name: "Atrium" }]);
  expect(screen.queryByLabelText("Name")).toBeNull();
});

test("shows what is wrong beside the field, and a conflict above the form", async () => {
  const screen = renderPage(<ProjectsPage />, {
    "GET /v1/projects": page([]),
    "POST /v1/projects": failure("invalid_request", { name: "Use 1 to 120 characters." }),
  });
  await screen.press("New project");
  await screen.press("Create project");
  expect(await screen.findByText("Use 1 to 120 characters.")).toBeTruthy();

  screen.answer("POST /v1/projects", failure("conflict"));
  await screen.press("Create project");
  expect((await screen.findByRole("alert")).textContent).toContain("conflict");
});
