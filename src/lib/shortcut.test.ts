import { describe, expect, it } from "vitest";
import { accelFromEvent, formatAccel } from "./shortcut";

const key = (code: string, mods: Partial<Record<"metaKey" | "ctrlKey" | "altKey" | "shiftKey", boolean>> = {}) => ({
  code,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

describe("shortcut", () => {
  it("builds accelerators on macOS", () => {
    expect(accelFromEvent(key("KeyB", { metaKey: true, altKey: true }), true)).toBe("CommandOrControl+Alt+B");
    expect(accelFromEvent(key("Space", { ctrlKey: true }), true)).toBe("Control+Space");
  });

  it("maps Ctrl to CommandOrControl elsewhere", () => {
    expect(accelFromEvent(key("Digit1", { ctrlKey: true, shiftKey: true }), false)).toBe("CommandOrControl+Shift+1");
  });

  it("refuses plain keys but allows function keys", () => {
    expect(accelFromEvent(key("KeyA"), false)).toBeNull();
    expect(accelFromEvent(key("F8"), false)).toBe("F8");
    expect(accelFromEvent(key("ShiftLeft", { shiftKey: true }), false)).toBeNull();
  });

  it("formats for display", () => {
    expect(formatAccel("CommandOrControl+Alt+B", true)).toBe("⌘⌥B");
    expect(formatAccel("CommandOrControl+Alt+B", false)).toBe("Ctrl+Alt+B");
  });
});
