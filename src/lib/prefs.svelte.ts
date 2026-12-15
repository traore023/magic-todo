// Reactive settings shared by a window: loads them once, follows changes
// made from any other window, and applies theme and language.

import { settings as api, onSettingsChanged } from "./api";
import { list, resolveLang, translate, type StringKey } from "./i18n";
import type { Lang } from "./dates";
import type { Settings } from "./types";

export const prefs = $state<{ settings: Settings | null; lang: Lang }>({
  settings: null,
  lang: resolveLang("system"),
});

const media = window.matchMedia("(prefers-color-scheme: dark)");

function applyTheme() {
  const pref = prefs.settings?.theme ?? "system";
  const dark = pref === "dark" || (pref === "system" && media.matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

function apply(s: Settings) {
  prefs.settings = s;
  prefs.lang = resolveLang(s.language);
  document.documentElement.lang = prefs.lang;
  applyTheme();
}

export async function initPrefs(): Promise<Settings> {
  applyTheme();
  media.addEventListener("change", applyTheme);
  const s = await api.get();
  apply(s);
  await onSettingsChanged(apply);
  return s;
}

/** Translate with the window's current language (reactive in templates). */
export function t(key: StringKey, params?: Record<string, string | number>): string {
  return translate(prefs.lang, key, params);
}

export function tl(key: "days" | "daysLong"): string[] {
  return list(prefs.lang, key);
}
