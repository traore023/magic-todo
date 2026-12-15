<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { Menu } from "@tauri-apps/api/menu";
  import { app, breaks, onPanelShown, onTasksChanged, tasks } from "$lib/api";
  import { initPrefs, prefs, t } from "$lib/prefs.svelte";

  let count = $state(0);
  let bump = $state(false);
  let hovered = $state(false);

  const size = $derived(prefs.settings?.bubbleSize ?? 60);
  const idleOpacity = $derived(prefs.settings?.bubbleIdleOpacity ?? 0.9);
  const label = $derived(count > 0 ? t("bubble.tasksLeft", { n: count }) : t("bubble.allDone"));
  const badgeText = $derived(count > 99 ? "99+" : String(count));

  function setCount(n: number) {
    if (n !== count) {
      bump = true;
      setTimeout(() => (bump = false), 450);
    }
    count = n;
  }

  onMount(() => {
    initPrefs();
    tasks.count().then(setCount);
    onTasksChanged(setCount);
    onPanelShown(() => tasks.count().then(setCount));
  });

  // A press becomes a drag once the pointer moves a few pixels; otherwise it
  // is a click that toggles the panel.
  let press: { x: number; y: number } | null = null;
  let dragging = false;

  function onPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    press = { x: e.screenX, y: e.screenY };
    dragging = false;
  }

  function onPointerMove(e: PointerEvent) {
    if (!press || dragging || (e.buttons & 1) === 0) return;
    if (Math.hypot(e.screenX - press.x, e.screenY - press.y) > 4) {
      dragging = true;
      press = null;
      getCurrentWindow().startDragging();
    }
  }

  function onPointerUp(e: PointerEvent) {
    if (e.button !== 0) return;
    if (press && !dragging) app.togglePanel();
    press = null;
    dragging = false;
  }

  async function onContextMenu(e: MouseEvent) {
    e.preventDefault();
    const menu = await Menu.new({
      items: [
        { id: "add", text: t("menu.addTask"), action: () => app.showPanel() },
        { id: "open", text: t("menu.openTasks"), action: () => app.showPanel() },
        { item: "Separator" },
        { id: "break", text: t("menu.breakNow"), action: () => breaks.start() },
        { id: "settings", text: t("menu.settings"), action: () => app.openSettings() },
        { id: "hide", text: t("menu.hideBubble"), action: () => app.setBubbleVisible(false) },
        { item: "Separator" },
        { id: "quit", text: t("menu.quit"), action: () => app.quit() },
      ],
    });
    await menu.popup();
  }
</script>

<div class="stage">
  <button
    class="bubble"
    class:done={count === 0}
    class:bump
    style:--size="{size}px"
    style:opacity={hovered ? 1 : idleOpacity}
    aria-label={label}
    title={label}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointerenter={() => (hovered = true)}
    onpointerleave={() => (hovered = false)}
    oncontextmenu={onContextMenu}
  >
    <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
      {#if count === 0}
        <path d="M6.5 12.5l3.5 3.5 7.5-8" />
      {:else}
        <path d="M5 7.5l1.5 1.5L9 6.5M5 13.5l1.5 1.5L9 12.5M12.5 8h6.5M12.5 14h6.5" />
      {/if}
    </svg>

    {#if count > 0}
      <span class="badge" class:wide={badgeText.length > 1}>{badgeText}</span>
    {:else}
      <span class="badge ok" aria-hidden="true">
        <svg viewBox="0 0 24 24"><path d="M6 12.5l4 4 8-9" /></svg>
      </span>
    {/if}
  </button>
</div>

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
    overflow: hidden;
  }

  .stage {
    width: 100vw;
    height: 100vh;
    display: grid;
    place-items: center;
  }

  .bubble {
    position: relative;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    background:
      radial-gradient(circle at 30% 25%, rgba(255, 255, 255, 0.35), transparent 55%),
      var(--gradient);
    box-shadow:
      0 6px 16px rgba(76, 52, 200, 0.35),
      0 1px 3px rgba(0, 0, 0, 0.2),
      inset 0 -3px 8px rgba(0, 0, 0, 0.12);
    display: grid;
    place-items: center;
    color: #fff;
    transition:
      transform 0.25s var(--ease-spring),
      opacity 0.25s var(--ease),
      box-shadow 0.25s var(--ease);
    touch-action: none;
  }
  .bubble:hover {
    transform: scale(1.06);
    box-shadow:
      0 10px 24px rgba(76, 52, 200, 0.45),
      0 1px 3px rgba(0, 0, 0, 0.2),
      inset 0 -3px 8px rgba(0, 0, 0, 0.12);
  }
  .bubble:active {
    transform: scale(0.96);
  }
  .bubble:focus-visible {
    outline: none;
  }

  .glyph {
    width: 48%;
    height: 48%;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .badge {
    position: absolute;
    top: -4%;
    right: -4%;
    min-width: calc(var(--size) * 0.38);
    height: calc(var(--size) * 0.38);
    padding: 0 calc(var(--size) * 0.08);
    border-radius: 999px;
    background: var(--badge);
    color: #fff;
    font-size: calc(var(--size) * 0.22);
    font-weight: 700;
    line-height: calc(var(--size) * 0.38);
    font-variant-numeric: tabular-nums;
    text-align: center;
    box-shadow:
      0 0 0 2px #fff,
      0 2px 6px rgba(229, 72, 77, 0.5);
  }
  .badge.wide {
    right: -10%;
  }
  .badge.ok {
    width: calc(var(--size) * 0.38);
    min-width: 0;
    padding: 0;
    background: var(--success);
    box-shadow:
      0 0 0 2px #fff,
      0 2px 6px rgba(22, 163, 74, 0.45);
    display: grid;
    place-items: center;
  }
  .badge.ok svg {
    width: calc(var(--size) * 0.24);
    height: calc(var(--size) * 0.24);
    fill: none;
    stroke: #fff;
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .bump .badge {
    animation: pop 0.45s var(--ease-spring);
  }
  @keyframes pop {
    0% {
      transform: scale(0.6);
    }
    60% {
      transform: scale(1.18);
    }
    100% {
      transform: scale(1);
    }
  }
</style>
