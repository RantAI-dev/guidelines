import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";

type Answer = { status: number; body: unknown };

/** The answer of a list endpoint. */
export function page(data: unknown[], nextCursor: string | null = null): Answer {
  return { status: 200, body: { data, nextCursor } };
}

/** An error answer: `failure("conflict")`, `failure("invalid_request", { name: "Too long." })`. */
export function failure(code: string, fields: Record<string, string> = {}): Answer {
  const errors = Object.entries(fields).map(([field, message]) => ({
    field: `/${field}`,
    code,
    message,
  }));
  return {
    status: 400,
    body: { error: { code, message: `Failed: ${code}.`, requestId: "test", errors } },
  };
}

/**
 * Shows a screen with a server that gives fixed answers, by method and path:
 * `renderPage(<ProjectsPage />, { "GET /v1/projects": page([]) })`.
 */
export function renderPage(screen: ReactNode, answers: Record<string, Answer>) {
  cleanup();
  const sent: { route: string; body: unknown }[] = [];
  const answer = async (request: Request) => {
    const route = `${request.method} ${new URL(request.url).pathname}`;
    const text = await request.text();
    sent.push({ route, body: text === "" ? undefined : JSON.parse(text) });
    const found = answers[route];
    if (found === undefined) throw new Error(`the test has no answer for "${route}"`);
    return Response.json(found.body, { status: found.status });
  };
  globalThis.fetch = answer as unknown as typeof fetch;

  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const view = render(<QueryClientProvider client={client}>{screen}</QueryClientProvider>);
  const user = userEvent.setup();
  return {
    ...view,
    /** Presses the button with this name, and waits until no request is running. */
    press: async (name: string) => {
      await user.click(await view.findByRole("button", { name }));
      await waitFor(() => {
        if (client.isMutating() + client.isFetching() > 0) throw new Error("still loading");
      });
    },
    fill: async (label: string, value: string) => {
      const field = await view.findByLabelText(label);
      await user.clear(field);
      if (value !== "") await user.type(field, value);
    },
    /** The bodies sent to a route, in order. */
    sent: (route: string) => sent.filter((one) => one.route === route).map((one) => one.body),
    answer: (route: string, next: Answer) => {
      answers[route] = next;
    },
  };
}
