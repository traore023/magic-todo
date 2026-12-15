import { describe, expect, it } from "vitest";
import { addDays, dayLabel, daysBetween, formatCountdown, groupByDay, shortDayLabel, todayISO } from "./dates";

describe("dates", () => {
  it("formats today as YYYY-MM-DD in local time", () => {
    expect(todayISO(new Date(2026, 11, 5, 23, 59))).toBe("2026-12-05");
  });

  it("adds days across month and year boundaries", () => {
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2026-03-01", -1)).toBe("2026-02-28");
  });

  it("counts days between two dates", () => {
    expect(daysBetween("2026-12-15", "2026-12-18")).toBe(3);
    expect(daysBetween("2026-12-15", "2026-12-14")).toBe(-1);
  });

  it("uses relative words near today", () => {
    const today = "2026-12-15";
    expect(dayLabel("2026-12-15", "fr", today)).toBe("Aujourd’hui");
    expect(dayLabel("2026-12-16", "fr", today)).toBe("Demain");
    expect(dayLabel("2026-12-14", "en", today)).toBe("Yesterday");
    expect(dayLabel("2026-12-18", "en", today)).toMatch(/Friday/);
  });

  it("groups consecutive items by day", () => {
    const groups = groupByDay(["a1", "a2", "b1"], (s) => s[0]);
    expect(groups).toEqual([
      { day: "a", items: ["a1", "a2"] },
      { day: "b", items: ["b1"] },
    ]);
  });

  it("formats a countdown", () => {
    expect(formatCountdown(300)).toBe("05:00");
    expect(formatCountdown(61.2)).toBe("01:02");
    expect(formatCountdown(-4)).toBe("00:00");
  });

  it("labels a chosen day by its date, the weekday apart", () => {
    const today = "2026-12-15";
    expect(shortDayLabel("2026-12-22", "fr", today)).toEqual({ date: "22 décembre", weekday: "Mardi" });
    expect(shortDayLabel("2026-12-24", "en", today).date).toBe("December 24");
    expect(shortDayLabel("2027-01-05", "fr", today).date).toBe("5 janvier 2027");
    expect(shortDayLabel("2026-12-16", "fr", today)).toEqual({ date: "Demain", weekday: null });
  });
});
