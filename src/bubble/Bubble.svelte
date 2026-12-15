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

  // The bubble's window is never the active one (it must not steal focus), and
  // macOS ignores CSS cursors in inactive windows: ask the window itself.
  function showHand(on: boolean) {
    getCurrentWindow()
      .setCursorIcon(on ? "hand" : "default")
      .catch(() => {});
  }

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
    onpointerenter={() => {
      hovered = true;
      showHand(true);
    }}
    onpointerleave={() => {
      hovered = false;
      showHand(false);
    }}
    oncontextmenu={onContextMenu}
  >
    <img class="logo" src="/bubble.png" alt="" draggable="false" />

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
    /* The app logo, cut into a circle. No shadow: it stays crisp on any background. */
    border-radius: 50%;
    cursor: pointer;
    display: grid;
    place-items: center;
    color: #fff;
    transition:
      transform 0.25s var(--ease-spring),
      opacity 0.25s var(--ease);
    touch-action: none;
  }
  .bubble:hover {
    transform: scale(1.06);
  }
  .bubble:active {
    transform: scale(0.96);
  }
  .bubble:focus-visible {
    outline: none;
  }

  .logo {
    width: 100%;
    height: 100%;
    display: block;
    border-radius: inherit;
    pointer-events: none;
    user-select: none;
  }
  .badge {
    position: absolute;
    top: -6%;
    right: -6%;
    /* Snug around the number: a circle for one digit, a pill for "12" or "99+". */
    min-width: max(13px, calc(var(--size) * 0.31));
    height: max(13px, calc(var(--size) * 0.31));
    padding: 0 max(3px, calc(var(--size) * 0.05));
    border-radius: 999px;
    background: var(--badge);
    color: #fff;
    font-size: max(9px, calc(var(--size) * 0.22));
    font-weight: 700;
    line-height: max(13px, calc(var(--size) * 0.31));
    font-variant-numeric: tabular-nums;
    text-align: center;
    box-shadow: 0 0 0 1.5px #fff;
  }
  .badge.wide {
    right: -12%;
  }
  .badge.ok {
    width: max(13px, calc(var(--size) * 0.31));
    min-width: 0;
    padding: 0;
    background: var(--success);
    box-shadow: 0 0 0 1.5px #fff;
    display: grid;
    place-items: center;
  }
  .badge.ok svg {
    width: calc(var(--size) * 0.2);
    height: calc(var(--size) * 0.2);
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
