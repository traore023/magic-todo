<script lang="ts">
  // A small calendar popover. It replaces the system date picker, which looks
  // out of place in a transparent window, and closes like any menu: click
  // outside or press Escape.
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { prefs, t, tl } from "$lib/prefs.svelte";
  import { LOCALES } from "$lib/i18n";
  import { addDays, dayLabel, parseISODay, toISODay, todayISO } from "$lib/dates";

  let {
    anchor,
    value,
    min,
    onpick,
    onclose,
  }: {
    /** Element the popover is attached to. */
    anchor: HTMLElement;
    value: string;
    /** First selectable day (YYYY-MM-DD). */
    min?: string;
    onpick: (day: string) => void;
    onclose: () => void;
  } = $props();

  const today = todayISO();
  // svelte-ignore state_referenced_locally
  const start = parseISODay(value || today);
  let year = $state(start.getFullYear());
  let month = $state(start.getMonth());
  let el: HTMLDivElement | undefined = $state();
  let pos = $state({ top: 0, left: 0, up: false });

  const nextMonday = (() => {
    const d = parseISODay(today);
    const offset = ((8 - d.getDay()) % 7) || 7; // getDay: 0 = Sunday
    return addDays(today, offset);
  })();

  const title = $derived.by(() => {
    const s = new Date(year, month, 1).toLocaleDateString(LOCALES[prefs.lang], { month: "long", year: "numeric" });
    return s.charAt(0).toLocaleUpperCase(LOCALES[prefs.lang]) + s.slice(1);
  });

  /** 6 weeks starting on Monday, so the grid never jumps in height. */
  const cells = $derived.by(() => {
    const first = new Date(year, month, 1);
    const lead = (first.getDay() + 6) % 7;
    const startDay = new Date(year, month, 1 - lead);
    return Array.from({ length: 42 }, (_, i) => {
      const d = new Date(startDay.getFullYear(), startDay.getMonth(), startDay.getDate() + i);
      const iso = toISODay(d);
      return { iso, day: d.getDate(), outside: d.getMonth() !== month, disabled: !!min && iso < min };
    });
  });

  const canGoBack = $derived(!min || toISODay(new Date(year, month, 0)) >= min);

  function shift(n: number) {
    const d = new Date(year, month + n, 1);
    year = d.getFullYear();
    month = d.getMonth();
  }

  function pick(day: string) {
    if (min && day < min) return;
    onpick(day);
    onclose();
  }

  function place() {
    if (!el) return;
    const a = anchor.getBoundingClientRect();
    const w = el.offsetWidth;
    const h = el.offsetHeight;
    const margin = 8;
    const left = Math.min(Math.max(margin, a.right - w), window.innerWidth - w - margin);
    const below = a.bottom + 6;
    const up = below + h > window.innerHeight - margin && a.top - 6 - h >= margin;
    pos = { top: up ? a.top - 6 - h : Math.min(below, window.innerHeight - h - margin), left, up };
  }

  onMount(() => {
    place();
    el?.querySelector<HTMLButtonElement>(".day.selected, .day.today")?.focus();

    const outside = (e: PointerEvent) => {
      const target = e.target as Node;
      if (!el?.contains(target) && !anchor.contains(target)) onclose();
    };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        e.preventDefault();
        onclose();
        anchor.focus();
      }
    };
    // Capture phase, so it runs before the click that may reopen it.
    document.addEventListener("pointerdown", outside, true);
    document.addEventListener("keydown", keys, true);
    window.addEventListener("resize", place);
    window.addEventListener("blur", onclose);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      document.removeEventListener("keydown", keys, true);
      window.removeEventListener("resize", place);
      window.removeEventListener("blur", onclose);
    };
  });

  /** Moves the popover to <body> so no parent can clip it or cover it. */
  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function onGridKey(e: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
    const step = steps[e.key];
    const current = (document.activeElement as HTMLElement | null)?.dataset.day;
    if (!step || !current) return;
    e.preventDefault();
    const next = addDays(current, step);
    if (min && next < min) return;
    const d = parseISODay(next);
    if (d.getMonth() !== month || d.getFullYear() !== year) {
      year = d.getFullYear();
      month = d.getMonth();
    }
    requestAnimationFrame(() => el?.querySelector<HTMLButtonElement>(`[data-day="${next}"]`)?.focus());
  }
</script>

<div
  bind:this={el}
  use:portal
  class="picker"
  class:up={pos.up}
  style:top="{pos.top}px"
  style:left="{pos.left}px"
  role="dialog"
  aria-label={t("add.pickDate")}
>
  <div class="quick">
    {#if !min || min <= today}
      <button type="button" class:on={value === today} onclick={() => pick(today)}>{t("today")}</button>
    {/if}
    <button type="button" class:on={value === addDays(today, 1)} onclick={() => pick(addDays(today, 1))}>
      {dayLabel(addDays(today, 1), prefs.lang)}
    </button>
    <button type="button" class:on={value === nextMonday} onclick={() => pick(nextMonday)}>{t("date.nextMonday")}</button>
  </div>

  <div class="head">
    <span class="title">{title}</span>
    <button
      type="button"
      class="nav"
      onclick={() => shift(-1)}
      disabled={!canGoBack}
      aria-label={t("date.prevMonth")}
      title={t("date.prevMonth")}><Icon name="chevronLeft" size={16} /></button
    >
    <button type="button" class="nav" onclick={() => shift(1)} aria-label={t("date.nextMonth")} title={t("date.nextMonth")}>
      <Icon name="chevronRight" size={16} />
    </button>
  </div>

  <div class="week" aria-hidden="true">
    {#each tl("days") as d, i (i)}<span>{d}</span>{/each}
  </div>

  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="grid" onkeydown={onGridKey}>
    {#each cells as c (c.iso)}
      <button
        type="button"
        class="day"
        class:outside={c.outside}
        class:today={c.iso === today}
        class:selected={c.iso === value}
        data-day={c.iso}
        disabled={c.disabled}
        tabindex={c.iso === value || (!value && c.iso === today) ? 0 : -1}
        onclick={() => pick(c.iso)}>{c.day}</button
      >
    {/each}
  </div>
</div>

<style>
  .picker {
    position: fixed;
    z-index: 50;
    width: 252px;
    padding: 10px;
    border-radius: 14px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-card);
    animation: drop 0.14s var(--ease);
    transform-origin: top right;
  }
  .picker.up {
    transform-origin: bottom right;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: scale(0.96);
    }
  }

  .quick {
    display: flex;
    gap: 4px;
    padding-bottom: 8px;
    margin-bottom: 6px;
    border-bottom: 1px solid var(--border);
  }
  .quick {
    flex-wrap: wrap;
  }
  .quick button {
    flex: 1 1 auto;
    height: 28px;
    padding: 0 8px;
    border-radius: 8px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-2);
    background: var(--surface);
    white-space: nowrap;
  }
  .quick button:hover {
    background: var(--hover);
    color: var(--text);
  }
  .quick button.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 2px 0 6px 4px;
  }
  .title {
    flex: 1;
    font-weight: 600;
    font-size: 13px;
  }
  .nav {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 7px;
    color: var(--text-2);
  }
  .nav:hover:not(:disabled) {
    background: var(--hover);
    color: var(--text);
  }
  .nav:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .week,
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
  }
  .week span {
    text-align: center;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    padding: 2px 0 4px;
  }
  .day {
    height: 31px;
    border-radius: 8px;
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    position: relative;
  }
  .day:hover:not(:disabled) {
    background: var(--hover);
  }
  .day:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .day.outside {
    color: var(--muted);
  }
  .day.today {
    color: var(--accent);
    font-weight: 700;
  }
  .day.today::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 4px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: currentColor;
  }
  .day.selected {
    color: #fff;
    font-weight: 600;
    background: linear-gradient(135deg, var(--accent), #a855f7);
    box-shadow: 0 2px 8px var(--accent-ring);
  }
  .day.selected:hover {
    background: linear-gradient(135deg, var(--accent), #a855f7);
  }
  .day:disabled {
    opacity: 0.28;
    cursor: default;
  }
</style>
