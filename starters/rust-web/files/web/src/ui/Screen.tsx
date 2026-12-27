import type { ReactNode } from "react";

type Props = { title: string; actions?: ReactNode; children: ReactNode };

/** A screen: its title, what can be done on it, and its content. */
export function Screen({ title, actions, children }: Props) {
  return (
    <main className="mx-auto grid w-full max-w-4xl content-start gap-6 px-4 py-6 sm:px-8 sm:py-10">
      <header className="flex min-h-9 flex-wrap items-center justify-between gap-4">
        <h1 className="font-semibold text-2xl tracking-tight">{title}</h1>
        {actions}
      </header>
      {children}
    </main>
  );
}
