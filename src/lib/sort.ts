// Orders for the task lists. "manual" keeps the order the user dragged.
import type { Task, TaskSort } from "./types";

const byPosition = (a: Task, b: Task) => a.position - b.position || a.id - b.id;

const COMPARE: Record<TaskSort, (a: Task, b: Task) => number> = {
  manual: byPosition,
  // Highest priority first; same priority keeps the user's order.
  priority: (a, b) => b.priority - a.priority || byPosition(a, b),
  // Earliest time first; tasks without a time come after.
  time: (a, b) => {
    if (a.dueTime && b.dueTime) return a.dueTime.localeCompare(b.dueTime) || byPosition(a, b);
    if (a.dueTime) return -1;
    if (b.dueTime) return 1;
    return byPosition(a, b);
  },
  // In the order they were added, oldest first.
  added: (a, b) => a.createdAt.localeCompare(b.createdAt) || a.id - b.id,
};

export const SORTS: TaskSort[] = ["manual", "priority", "time", "added"];

export function sortTasks(tasks: Task[], sort: TaskSort): Task[] {
  return [...tasks].sort(COMPARE[sort] ?? byPosition);
}
