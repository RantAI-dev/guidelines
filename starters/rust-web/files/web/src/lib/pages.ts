import { useInfiniteQuery } from "@tanstack/react-query";
import type { ApiError } from "../contracts/client";

type Page<Row> = { data: Row[]; nextCursor: string | null };

export type Pages<Row> = {
  rows: Row[] | undefined;
  error: ApiError | null;
  retry: () => void;
  /** Loads the next page, or undefined on the last one. */
  more: (() => void) | undefined;
  isLoadingMore: boolean;
};

/** The rows of a list endpoint, page by page. Show them with `PagedList`. */
export function usePages<Row>(
  key: readonly unknown[],
  load: (query: { cursor?: string }) => Promise<Page<Row>>,
): Pages<Row> {
  const query = useInfiniteQuery<Page<Row>, ApiError>({
    queryKey: key,
    queryFn: ({ pageParam }) => load(typeof pageParam === "string" ? { cursor: pageParam } : {}),
    initialPageParam: null,
    getNextPageParam: (page) => page.nextCursor,
  });
  return {
    rows: query.data?.pages.flatMap((page) => page.data),
    error: query.error,
    retry: () => void query.refetch(),
    more: query.hasNextPage ? () => void query.fetchNextPage() : undefined,
    isLoadingMore: query.isFetchingNextPage,
  };
}
