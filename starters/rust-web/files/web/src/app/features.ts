import { projects } from "../features/projects";
// new-feature: import
import type { Feature } from "../lib/feature";

/** Every feature, in the order of the menu. The first is the start page. */
export const features: [Feature, ...Feature[]] = [
  projects,
  // new-feature: list
];
