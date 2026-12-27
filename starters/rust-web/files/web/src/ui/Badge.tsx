import type { ReactNode } from "react";

/** A state in one or two words, beside the thing it belongs to. */
export function Badge({ children }: { children: ReactNode }) {
  return <span className="rounded-full bg-sunken px-2 py-0.5 text-muted text-xs">{children}</span>;
}
