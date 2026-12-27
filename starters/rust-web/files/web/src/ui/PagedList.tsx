import type { ReactNode } from "react";
import type { Pages } from "../lib/pages";
import { Button } from "./Button";

type Props<Row> = {
  pages: Pages<Row>;
  /** Shown when there are no rows: say what will be here and how to add the first. */
  empty: string;
  /** One row, usually a `ListRow`. */
  children: (row: Row) => ReactNode;
};

/** A list with its loading, empty, error and "show more" states. */
export function PagedList<Row extends { id: string }>({ pages, empty, children }: Props<Row>) {
  const { rows, error, retry, more, isLoadingMore } = pages;
  if (error !== null) {
    return (
      <div role="alert" className="flex flex-wrap items-center gap-3 text-sm">
        <p>{error.message}</p>
        <Button onClick={retry}>Try again</Button>
      </div>
    );
  }
  if (rows === undefined) return <LoadingRows />;
  if (rows.length === 0) return <p className="py-10 text-muted">{empty}</p>;
  return (
    <div className="grid justify-items-start gap-4">
      <ul className="w-full divide-y divide-line border-line border-y">
        {rows.map((row) => (
          <li key={row.id}>{children(row)}</li>
        ))}
      </ul>
      {more !== undefined && (
        <Button onClick={more} isBusy={isLoadingMore}>
          Show more
        </Button>
      )}
    </div>
  );
}

type RowProps = { title: string; note?: ReactNode; badge?: ReactNode; actions?: ReactNode };

/** One line of a list: what it is, a note under it, and what can be done with it. */
export function ListRow({ title, note, badge, actions }: RowProps) {
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 py-3">
      <div className="min-w-0 flex-1 basis-56">
        <p className="flex items-center gap-2">
          <span className="truncate font-medium">{title}</span>
          {badge}
        </p>
        {note !== undefined && <p className="text-muted text-sm tabular-nums">{note}</p>}
      </div>
      <div className="flex gap-1">{actions}</div>
    </div>
  );
}

function LoadingRows() {
  return (
    <div role="status" aria-label="Loading" className="divide-y divide-line border-line border-y">
      {["w-2/5", "w-1/3", "w-1/2"].map((width) => (
        <div key={width} className="py-5">
          <div className={`h-4 motion-safe:animate-pulse rounded bg-sunken ${width}`} />
        </div>
      ))}
    </div>
  );
}
