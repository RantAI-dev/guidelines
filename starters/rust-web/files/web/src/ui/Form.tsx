import type { ReactNode } from "react";

type Failure = { message: string; fields: Record<string, string> };

type Action = { error: Failure | null; submittedAt: number };

/**
 * Why the last of these actions failed, unless the fields already say it. Give it every action of the
 * row or form, so that an old refusal goes away when the user does something else.
 */
export function FormError({ of }: { of: [Action, ...Action[]] }) {
  const { error } = of.reduce((last, one) => (one.submittedAt > last.submittedAt ? one : last));
  if (error === null || Object.keys(error.fields).length > 0) return null;
  return (
    <p role="alert" className="rounded-md bg-danger-soft px-3 py-2 text-danger text-sm">
      {error.message}
    </p>
  );
}

/** The buttons under a form's fields. */
export function FormActions({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-center gap-2">{children}</div>;
}
