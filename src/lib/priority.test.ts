import { describe, expect, it } from "vitest";
import { parsePriority } from "./priority";

describe("parsePriority", () => {
  it("reads !1 as high and removes it", () => {
    expect(parsePriority("Call the bank !1")).toEqual({ title: "Call the bank", priority: 3 });
  });
  it("works anywhere in the title", () => {
    expect(parsePriority("!3 water the plants")).toEqual({ title: "water the plants", priority: 1 });
    expect(parsePriority("send !2 invoice")).toEqual({ title: "send invoice", priority: 2 });
  });
  it("leaves ordinary exclamation marks alone", () => {
    expect(parsePriority("Call mum!")).toEqual({ title: "Call mum!", priority: null });
    expect(parsePriority("version 1!1")).toEqual({ title: "version 1!1", priority: null });
    expect(parsePriority("!4 nope")).toEqual({ title: "!4 nope", priority: null });
  });
});
