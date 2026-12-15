// Three priority levels, plus "none" (the default). The colours follow the
// convention most to-do apps share: red for high, orange for medium, blue for low.

import type { StringKey } from "./i18n";

export type Priority = 0 | 1 | 2 | 3;

/** From highest to lowest, then none: the order menus show them in. */
export const PRIORITIES: Priority[] = [3, 2, 1, 0];

export const PRIORITY_KEY: Record<Priority, StringKey> = {
  3: "priority.high",
  2: "priority.medium",
  1: "priority.low",
  0: "priority.none",
};

/** Short labels, for buttons side by side. */
export const PRIORITY_SHORT_KEY: Record<Priority, StringKey> = {
  3: "priority.short.high",
  2: "priority.short.medium",
  1: "priority.short.low",
  0: "priority.short.none",
};

/**
 * Reads "!1", "!2" or "!3" typed as a word in a new task's title
 * (1 = high, like most to-do apps) and returns the title without it.
 */
export function parsePriority(raw: string): { title: string; priority: Priority | null } {
  const match = raw.match(/(?:^|\s)!([123])(?=\s|$)/);
  if (!match) return { title: raw, priority: null };
  const priority = (4 - Number(match[1])) as Priority;
  const title = (raw.slice(0, match.index) + raw.slice(match.index! + match[0].length)).replace(/\s+/g, " ").trim();
  return { title, priority };
}
