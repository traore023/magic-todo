import { describe, expect, it } from "vitest";
import { sortTasks } from "./sort";
import type { Task } from "./types";

const task = (id: number, extra: Partial<Task>): Task => ({
  id,
  title: `t${id}`,
  dueDate: "2026-12-16",
  position: id,
  doneAt: null,
  createdAt: `2026-12-16T08:0${id}:00+01:00`,
  carried: 0,
  priority: 0,
  dueTime: null,
  ...extra,
});

const ids = (list: Task[]) => list.map((t) => t.id);

describe("sortTasks", () => {
  const list = [
    task(1, { position: 3, priority: 1, createdAt: "2026-12-16T09:00:00+01:00" }),
    task(2, { position: 1, priority: 3, dueTime: "14:00", createdAt: "2026-12-16T07:00:00+01:00" }),
    task(3, { position: 2, dueTime: "09:30", createdAt: "2026-12-16T08:00:00+01:00" }),
  ];
  it("keeps the dragged order by default", () => expect(ids(sortTasks(list, "manual"))).toEqual([2, 3, 1]));
  it("puts high priority first", () => expect(ids(sortTasks(list, "priority"))).toEqual([2, 1, 3]));
  it("orders by time, untimed last", () => expect(ids(sortTasks(list, "time"))).toEqual([3, 2, 1]));
  it("orders by when they were added", () => expect(ids(sortTasks(list, "added"))).toEqual([2, 3, 1]));
});
