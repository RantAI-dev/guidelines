import createClient from "openapi-fetch";
import type { components, paths } from "./api.gen";
import { session } from "./session";

/** A type of the API by its name in the Rust code: `Schema<"Project">`. */
export type Schema<Name extends keyof components["schemas"]> = components["schemas"][Name];

/** The typed API. Call it only in a feature's `queries.ts`, always inside `read()`. */
export const api = createClient<paths>({ baseUrl: location.origin, fetch: (r) => fetch(r) });

api.use({
  onRequest({ request }) {
    const token = session.token();
    if (token !== null) request.headers.set("authorization", `Bearer ${token}`);
    return request;
  },
});

/** Why a request failed. `code` is a row of `.agents/error-codes.tsv`, or `offline`. */
export class ApiError extends Error {
  constructor(
    readonly code: string,
    message: string,
    /** Message by field name, for a form: `{ name: "Use 1 to 120 characters." }`. */
    readonly fields: Record<string, string> = {},
  ) {
    super(message);
  }
}

type Result<Data> = { data?: Data; error?: unknown; response: Response };

/** The body of a good response. Anything else is thrown as an `ApiError`, which React Query keeps. */
export async function read<Data>(request: Promise<Result<Data>>): Promise<Data> {
  const result = await request.catch(() => {
    throw new ApiError(
      "offline",
      "The server did not answer. Check your connection and try again.",
    );
  });
  if (result.response.ok) return result.data as Data;
  throw toApiError(result.error);
}

function toApiError(body: unknown): ApiError {
  const error = (body as Partial<Schema<"ErrorBody">> | undefined)?.error;
  if (error === undefined) {
    return new ApiError("unavailable", "The service is not available. Try again later.");
  }
  const fields = (error.errors ?? []).map(({ field, message }) => [
    field.replace(/^\//, ""),
    message,
  ]);
  return new ApiError(error.code, error.message, Object.fromEntries(fields));
}
