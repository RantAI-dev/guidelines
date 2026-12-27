import { useMutation, useQueryClient } from "@tanstack/react-query";
import { type ApiError, api, read, type Schema } from "../../contracts/client";
import { usePages } from "../../lib/pages";

export type Project = Schema<"Project">;
type ProjectInput = Schema<"ProjectInput">;

const KEY = ["projects"];

export function useProjects() {
  return usePages(KEY, (query) => read(api.GET("/v1/projects", { params: { query } })));
}

/** Creates a project, or changes the one with `id`. */
export function useSaveProject(id: string | undefined) {
  const client = useQueryClient();
  return useMutation<Project, ApiError, ProjectInput>({
    mutationFn: (body) =>
      id === undefined
        ? read(api.POST("/v1/projects", { body }))
        : read(api.PATCH("/v1/projects/{id}", { params: { path: { id } }, body })),
    onSuccess: () => client.invalidateQueries({ queryKey: KEY }),
  });
}

export function useArchiveProject(id: string) {
  const client = useQueryClient();
  return useMutation<Project, ApiError, void>({
    mutationFn: () => read(api.POST("/v1/projects/{id}/archive", { params: { path: { id } } })),
    onSuccess: () => client.invalidateQueries({ queryKey: KEY }),
  });
}
