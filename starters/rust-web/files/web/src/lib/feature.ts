import type { ComponentType } from "react";

/** What a feature tells the app: where it is, its name in the menu, and its screen. */
export type Feature = { path: `/${string}`; label: string; Page: ComponentType };
