import { describe, expect, it } from "vitest";
import { translate } from "./i18n";

describe("i18n", () => {
  it("fills parameters and picks plural forms", () => {
    expect(translate("fr", "panel.remaining", { n: 1 })).toBe("1 restante");
    expect(translate("fr", "panel.remaining", { n: 3 })).toBe("3 restantes");
    expect(translate("en", "bubble.tasksLeft", { n: 1 })).toBe("1 task left today");
    expect(translate("en", "bubble.tasksLeft", { n: 0 })).toBe("0 tasks left today");
  });
});
