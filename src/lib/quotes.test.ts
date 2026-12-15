import { describe, expect, it } from "vitest";
import { LANGS } from "./i18n";
import { NUDGES, QUOTES, pickNudge, pickQuote } from "./quotes";

describe("break quotes", () => {
  it("has about 30 day lines and some evening lines in every language", () => {
    for (const lang of LANGS) {
      expect(QUOTES[lang].day.length, lang).toBeGreaterThanOrEqual(30);
      expect(QUOTES[lang].evening.length, lang).toBeGreaterThanOrEqual(8);
    }
  });

  it("every line mentions the name in a way that can be removed cleanly", () => {
    for (const lang of LANGS) {
      for (const line of [...QUOTES[lang].day, ...QUOTES[lang].evening]) {
        expect(line, `${lang}: ${line}`).toMatch(/[ ,]\{name\}/);
      }
    }
  });

  it("uses the name, or drops it gracefully", () => {
    const noon = new Date(2026, 11, 15, 12, 0);
    expect(pickQuote("fr", "Fabian", noon, () => 0)).toBe("Hé Fabian, c'est l'heure de faire une pause.");
    expect(pickQuote("fr", "", noon, () => 0)).toBe("Hé, c'est l'heure de faire une pause.");
  });

  it("switches to evening lines after 6 pm and avoids repeats", () => {
    const evening = new Date(2026, 11, 15, 20, 0);
    expect(pickQuote("fr", "Fabian", evening, () => 0)).toContain("À chaque jour suffit sa peine");
    const first = QUOTES.en.day[0];
    expect(pickQuote("en", "", new Date(2026, 11, 15, 10), () => 0, first)).not.toBe("Hey, it's time for a break.");
  });

  it("has nudges for skipped breaks in every language", () => {
    for (const lang of LANGS) {
      expect(NUDGES[lang].length, lang).toBeGreaterThanOrEqual(5);
      for (const line of NUDGES[lang]) expect(line, `${lang}: ${line}`).toMatch(/[ ,]\{name\}/);
    }
    expect(pickNudge("fr", "Fabian", 3, () => 0)).toBe(
      "Hé Fabian, ça fait 3 pauses que tu sautes. Pourquoi tu n'aimes pas les pauses ?",
    );
  });
});
