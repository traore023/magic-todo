// UI translations. Dictionaries live in ./locales, one file per language.
// To add a language: copy locales/en.ts, translate it, register it below,
// add its break messages in ./quotes.ts and its few strings in
// src-tauri/src/i18n.rs.

import type { LanguagePref } from "./types";
import en, { type Dict } from "./locales/en";
import fr from "./locales/fr";
import tr from "./locales/tr";
import de from "./locales/de";
import es from "./locales/es";

export const LANGS = ["en", "fr", "tr", "de", "es"] as const;
export type Lang = (typeof LANGS)[number];

/** Native names, shown as-is in every language. */
export const LANG_NAMES: Record<Lang, string> = {
  en: "English",
  fr: "Français",
  tr: "Türkçe",
  de: "Deutsch",
  es: "Español",
};

/** BCP 47 locale used to format dates in each language. */
export const LOCALES: Record<Lang, string> = {
  en: "en-US",
  fr: "fr-FR",
  tr: "tr-TR",
  de: "de-DE",
  es: "es-ES",
};

const dicts: Record<Lang, Dict> = { en, fr, tr, de, es };

export type StringKey = { [K in keyof Dict]: Dict[K] extends string ? K : never }[keyof Dict];

function isLang(code: string): code is Lang {
  return (LANGS as readonly string[]).includes(code);
}

export function resolveLang(pref: LanguagePref | undefined): Lang {
  if (pref && pref !== "system" && isLang(pref)) return pref;
  const nav = (typeof navigator !== "undefined" ? navigator.language : "en").slice(0, 2).toLowerCase();
  return isLang(nav) ? nav : "en";
}

/** Fills `{name}`, or drops it with the space/comma before it when empty. */
export function withName(template: string, name: string): string {
  const n = name.trim();
  return n ? template.replaceAll("{name}", n) : template.replaceAll(", {name}", "").replaceAll(" {name}", "");
}

export function translate(lang: Lang, key: StringKey, params: Record<string, string | number> = {}): string {
  let s = (dicts[lang][key] ?? dicts.en[key] ?? key) as string;
  // "one|many" strings pick a form from the `n` parameter.
  if (s.includes("|")) {
    const [one, many] = s.split("|");
    const n = Number(params.n ?? 0);
    s = (lang === "fr" ? n <= 1 : n === 1) ? one : many;
  }
  if ("name" in params) s = withName(s, String(params.name));
  for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
  return s;
}

export function list(lang: Lang, key: "days" | "daysLong"): string[] {
  return dicts[lang][key];
}
