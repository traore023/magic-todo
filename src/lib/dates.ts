// Calendar helpers. Tasks use local days as YYYY-MM-DD strings.

export type Lang = "fr" | "en";

const pad = (n: number) => String(n).padStart(2, "0");

export function toISODay(d: Date): string {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function todayISO(now = new Date()): string {
  return toISODay(now);
}

export function parseISODay(iso: string): Date {
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export function addDays(iso: string, n: number): string {
  const d = parseISODay(iso);
  d.setDate(d.getDate() + n);
  return toISODay(d);
}

export function daysBetween(fromISO: string, toISO: string): number {
  const ms = parseISODay(toISO).getTime() - parseISODay(fromISO).getTime();
  return Math.round(ms / 86_400_000);
}

const locale = (lang: Lang) => (lang === "fr" ? "fr-FR" : "en-US");

/** "Today", "Tomorrow", "Yesterday", or "Thursday, Dec 18". */
export function dayLabel(iso: string, lang: Lang, today = todayISO()): string {
  const diff = daysBetween(today, iso);
  const words = {
    fr: { 0: "Aujourd'hui", 1: "Demain", [-1]: "Hier" },
    en: { 0: "Today", 1: "Tomorrow", [-1]: "Yesterday" },
  }[lang] as Record<number, string>;
  if (diff in words) return words[diff];
  const d = parseISODay(iso);
  const sameYear = d.getFullYear() === parseISODay(today).getFullYear();
  const label = d.toLocaleDateString(locale(lang), {
    weekday: "long",
    day: "numeric",
    month: "long",
    ...(sameYear ? {} : { year: "numeric" }),
  });
  return label.charAt(0).toUpperCase() + label.slice(1);
}

/** Long form for the panel header: "mardi 15 décembre". */
export function longDate(iso: string, lang: Lang): string {
  const s = parseISODay(iso).toLocaleDateString(locale(lang), { weekday: "long", day: "numeric", month: "long" });
  return s.charAt(0).toUpperCase() + s.slice(1);
}

export function timeOf(rfc3339: string, lang: Lang): string {
  return new Date(rfc3339).toLocaleTimeString(locale(lang), { hour: "2-digit", minute: "2-digit" });
}

/** Groups items by a day key, keeping the input order. */
export function groupByDay<T>(items: T[], key: (item: T) => string): { day: string; items: T[] }[] {
  const groups: { day: string; items: T[] }[] = [];
  for (const item of items) {
    const day = key(item);
    const last = groups[groups.length - 1];
    if (last && last.day === day) last.items.push(item);
    else groups.push({ day, items: [item] });
  }
  return groups;
}

/** Local day of an RFC 3339 timestamp. */
export function dayOf(rfc3339: string): string {
  return toISODay(new Date(rfc3339));
}

export function formatCountdown(totalSecs: number): string {
  const s = Math.max(0, Math.ceil(totalSecs));
  return `${pad(Math.floor(s / 60))}:${pad(s % 60)}`;
}
