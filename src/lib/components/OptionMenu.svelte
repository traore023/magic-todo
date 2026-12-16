<script lang="ts" generics="V extends string">
  // A small menu of choices with a check on the current one. Lives on <body>
  // so no list can clip it; closes on an outside click or Escape.
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    anchor,
    label,
    value,
    options,
    onpick,
    onclose,
  }: {
    anchor: HTMLElement;
    label: string;
    value: V;
    options: { value: V; label: string }[];
    onpick: (v: V) => void;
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
        opts[(i + (e.key === "ArrowDown" ? 1 : -1) + opts.length) % opts.length]?.focus();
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

<div bind:this={el} use:portal class="menu" role="menu" aria-label={label} style:top="{pos.top}px" style:left="{pos.left}px">
  <div class="head">{label}</div>
  {#each options as o (o.value)}
    <button
      class="opt"
      class:current={value === o.value}
      role="menuitemradio"
      aria-checked={value === o.value}
      onclick={() => {
        onpick(o.value);
        onclose();
      }}
    >
      <span class="label">{o.label}</span>
      {#if value === o.value}<Icon name="check" size={14} stroke={2.6} />{/if}
    </button>
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 1000;
    min-width: 190px;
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
  .head {
    padding: 4px 9px 6px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--muted);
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
</style>
