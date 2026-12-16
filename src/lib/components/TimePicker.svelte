<script lang="ts">
  // Pick a time with two clicks: an hour, then the minutes. No typing.
  // Lives on <body> like the date picker (same "picker" class, so the
  // composer treats a click in it as inside).
  import { onMount, tick } from "svelte";
  import { t } from "$lib/prefs.svelte";

  let {
    anchor,
    value,
    onpick,
    onclose,
  }: {
    anchor: HTMLElement;
    /** "HH:MM" or "" */
    value: string;
    onpick: (time: string) => void;
    onclose: () => void;
  } = $props();

  const pad = (n: number) => String(n).padStart(2, "0");
  const HOURS = Array.from({ length: 24 }, (_, i) => i);
  const MINUTES = Array.from({ length: 12 }, (_, i) => i * 5);

  // Start on the chosen time, or the next full hour.
  // svelte-ignore state_referenced_locally
  const initial = value ? value.split(":").map(Number) : [(new Date().getHours() + 1) % 24, 0];
  let hour = $state<number>(initial[0]);
  // svelte-ignore state_referenced_locally
  let minute = $state<number | null>(value ? initial[1] : null);

  let el: HTMLDivElement | undefined = $state();
  let pos = $state({ top: 0, left: 0 });

  function place() {
    if (!el) return;
    const a = anchor.getBoundingClientRect();
    const w = el.offsetWidth;
    const h = el.offsetHeight;
    const m = 8;
    const left = Math.min(Math.max(m, a.left), window.innerWidth - w - m);
    const below = a.bottom + 6;
    const top = below + h > window.innerHeight - m && a.top - 6 - h >= m ? a.top - 6 - h : Math.min(below, window.innerHeight - h - m);
    pos = { top, left };
  }

  function pickHour(h: number) {
    hour = h;
    // Choosing an hour already gives a usable time; the minutes refine it.
    onpick(`${pad(h)}:${pad(minute ?? 0)}`);
  }

  function pickMinute(m: number) {
    minute = m;
    onpick(`${pad(hour)}:${pad(m)}`);
    onclose();
  }

  onMount(() => {
    place();
    tick().then(() => {
      el?.querySelector(".col.hours .on")?.scrollIntoView({ block: "center" });
      el?.querySelector<HTMLButtonElement>(".col.hours .on")?.focus();
    });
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

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }
</script>

<div bind:this={el} use:portal class="picker time-picker" role="dialog" aria-label={t("compose.time")} style:top="{pos.top}px" style:left="{pos.left}px">
  <div class="heads">
    <span>{t("time.hour")}</span>
    <span>{t("time.minutes")}</span>
  </div>
  <div class="cols">
    <div class="col hours">
      {#each HOURS as h (h)}
        <button type="button" class:on={hour === h} onclick={() => pickHour(h)}>{pad(h)}</button>
      {/each}
    </div>
    <div class="col minutes">
      {#each MINUTES as m (m)}
        <button type="button" class:on={minute === m} onclick={() => pickMinute(m)}>:{pad(m)}</button>
      {/each}
    </div>
  </div>
</div>

<style>
  .time-picker {
    position: fixed;
    z-index: 1000;
    width: 168px;
    padding: 6px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: 0 10px 28px rgba(20, 14, 50, 0.22);
    animation: pop 0.14s var(--ease);
  }
  @keyframes pop {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }
  .heads,
  .cols {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .heads span {
    padding: 2px 8px 6px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 196px;
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .col button {
    flex: none;
    height: 28px;
    border-radius: var(--radius-xs);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .col button:hover,
  .col button:focus-visible {
    background: var(--surface);
    outline: none;
  }
  .col button.on {
    color: #fff;
    background: var(--gradient);
    font-weight: 600;
  }
</style>
