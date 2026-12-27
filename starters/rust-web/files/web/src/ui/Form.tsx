import type { ReactNode } from "react";

type Failure = { message: string; fields: Record<string, string> };

/** Why a form or an action failed, unless the fields already say it. */
export function FormError({ error }: { error: Failure | null }) {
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
