import type { ReactNode } from "react";

const looks = {
  primary: "bg-accent text-on-accent hover:bg-accent-strong",
  quiet: "text-ink hover:bg-sunken",
  danger: "text-danger hover:bg-danger-soft",
};

type Props = {
  children: ReactNode;
  onClick?: (() => void) | undefined;
  /** One `primary` on a screen or form. `danger` for what cannot be undone. */
  look?: keyof typeof looks;
  type?: "button" | "submit";
  /** While the action runs: the button cannot be pressed again. */
  isBusy?: boolean;
};

export function Button({ children, onClick, look = "quiet", type = "button", isBusy }: Props) {
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={isBusy}
      className={`h-9 shrink-0 rounded-md px-3 font-medium text-sm transition-colors disabled:cursor-progress disabled:opacity-60 ${looks[look]}`}
    >
      {children}
    </button>
  );
}
