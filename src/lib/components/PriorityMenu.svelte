<script lang="ts">
  // A small menu to pick a task's priority. Like the date picker, it lives on
  // <body> so no list can clip it, and closes on an outside click or Escape.
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { t } from "$lib/prefs.svelte";
  import { PRIORITIES, PRIORITY_KEY, type Priority } from "$lib/priority";

  let {
    anchor,
    value,
    onpick,
    onclose,
  }: {
    anchor: HTMLElement;
    value: number;
    onpick: (p: Priority) => void;
    onclose: () => void;
  } = $props();

  let el: HTMLDivElement | undefined = $state();
  let pos = $state({ top: 0, left: 0 });

  function place() {
    if (!el) return;
    const a = anchor.getBoundingClientRect();
    const w = el.offsetWidth;
    const h = el.offsetHeight;
    const m = 8;
    const left = Math.min(Math.max(m, a.right - w), window.innerWidth - w - m);
    const below = a.bottom + 6;
    const top = below + h > window.innerHeight - m && a.top - 6 - h >= m ? a.top - 6 - h : Math.min(below, window.innerHeight - h - m);
    pos = { top, left };
  }

  function pick(p: Priority) {
    onpick(p);
    onclose();
  }

  onMount(() => {
    place();
    el?.querySelector<HTMLButtonElement>(".opt.current")?.focus();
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
      } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        const opts = [...(el?.querySelectorAll<HTMLButtonElement>(".opt") ?? [])];
        const i = opts.indexOf(document.activeElement as HTMLButtonElement);
        const next = (i + (e.key === "ArrowDown" ? 1 : -1) + opts.length) % opts.length;
        opts[next]?.focus();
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

<div bind:this={el} use:portal class="menu" role="menu" aria-label={t("priority")} style:top="{pos.top}px" style:left="{pos.left}px">
  {#each PRIORITIES as p (p)}
    <button class="opt" class:current={value === p} role="menuitemradio" aria-checked={value === p} onclick={() => pick(p)}>
      <span class="dot p{p}"></span>
      <span class="label">{t(PRIORITY_KEY[p])}</span>
      {#if value === p}<Icon name="check" size={14} stroke={2.6} />{/if}
    </button>
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 1000;
    min-width: 168px;
    padding: 5px;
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
  .opt {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 9px;
    border-radius: var(--radius-xs);
    color: var(--text);
    text-align: left;
  }
  .opt:hover,
  .opt:focus-visible {
    background: var(--surface);
    outline: none;
  }
  .opt :global(svg) {
    color: var(--accent);
  }
  .label {
    flex: 1;
  }
  .dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
  }
  .dot.p3 {
    border-color: var(--prio-high);
    background: var(--prio-high-soft);
  }
  .dot.p2 {
    border-color: var(--prio-medium);
    background: var(--prio-medium-soft);
  }
  .dot.p1 {
    border-color: var(--prio-low);
    background: var(--prio-low-soft);
  }
</style>
