<script lang="ts">
  import { onMount, tick } from "svelte";
  import { app, onPanelShown, onTasksChanged, settings as settingsApi, tasks } from "$lib/api";
  import { initPrefs, prefs, t } from "$lib/prefs.svelte";
  import { dayLabel, dayOf, groupByDay, longDate, todayISO } from "$lib/dates";
  import type { Task } from "$lib/types";
  import Icon from "$lib/components/Icon.svelte";
  import TaskRow from "$lib/components/TaskRow.svelte";
  import AddTask from "$lib/components/AddTask.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Celebration from "$lib/components/Celebration.svelte";
  import OptionMenu from "$lib/components/OptionMenu.svelte";
  import { SORTS, sortTasks } from "$lib/sort";
  import type { TaskSort } from "$lib/types";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  // The visible card sits 8px inside the transparent window, so the system's
  // resize edge is outside what you see, and macOS can't start a native resize
  // of a borderless window anyway. These grips straddle the visible edge and
  // resize the window themselves.
  let resizing: { x: number; width: number; fromLeft: boolean; pending: number | null } | null = null;

  function resizeStart(fromLeft: boolean, e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    resizing = { x: e.screenX, width: window.innerWidth, fromLeft, pending: null };
  }

  function resizeTarget(e: PointerEvent): number {
    const r = resizing!;
    const dx = e.screenX - r.x;
    return r.width + (r.fromLeft ? -dx : dx);
  }

  function resizeMove(e: PointerEvent) {
    const r = resizing;
    if (!r) return;
    const first = r.pending === null;
    r.pending = resizeTarget(e);
    if (!first) return;
    // One window resize per frame, however fast the mouse moves.
    requestAnimationFrame(() => {
      if (!resizing || resizing.pending === null) return;
      const w = resizing.pending;
      resizing.pending = null;
      app.resizePanel(w, resizing.fromLeft).catch(() => {});
    });
  }

  function resizeEnd(e: PointerEvent) {
    const r = resizing;
    if (!r) return;
    const width = resizeTarget(e);
    resizing = null;
    app.resizePanel(width, r.fromLeft, true).catch(() => {});
  }

  // Dragging the header (outside its buttons) moves the open panel.
  function headerDrag(e: PointerEvent) {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button, input, a")) return;
    e.preventDefault();
    getCurrentWindow()
      .startDragging()
      .catch(() => {});
  }

  type View = "today" | "upcoming" | "history";

  let view = $state<View>("today");
  let today = $state(todayISO());
  let todayTasks = $state<Task[]>([]);
  let overdue = $state<Task[]>([]);
  let upcoming = $state<Task[]>([]);
  let history = $state<Task[]>([]);
  let search = $state("");
  let doneToday = $state<Task[]>([]);
  const completedToday = $derived(doneToday.length);
  const showDone = $derived(prefs.settings?.panelShowDone ?? false);
  const sort = $derived<TaskSort>(prefs.settings?.taskSort ?? "manual");
  const sortedToday = $derived(sortTasks(todayTasks, sort));
  let composing = $state(false);
  let sortOpen = $state(false);
  let sortBtn: HTMLButtonElement | undefined = $state();

  async function setSort(v: TaskSort) {
    if (!prefs.settings || v === sort) return;
    const res = await settingsApi.save({ ...$state.snapshot(prefs.settings), taskSort: v });
    prefs.settings = res.settings;
  }
  let addInput: HTMLInputElement | undefined = $state();

  let celebrating = $state(false);
  let toast = $state<{ text: string; undo?: () => void } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;

  const upcomingGroups = $derived(
    groupByDay(upcoming, (t) => t.dueDate).map((g) => ({ ...g, items: sortTasks(g.items, sort) })),
  );
  const historyGroups = $derived(groupByDay(history, (t) => (t.doneAt ? dayOf(t.doneAt) : t.dueDate)));

  async function refresh() {
    today = todayISO();
    const [a, b, c, d, e] = await Promise.all([
      tasks.today(),
      tasks.overdue(),
      tasks.upcoming(),
      tasks.history(search),
      tasks.doneToday(),
    ]);
    todayTasks = a;
    overdue = b;
    upcoming = c;
    history = d;
    doneToday = e;
  }

  function showToast(text: string, undo?: () => void) {
    clearTimeout(toastTimer);
    toast = { text, undo };
    toastTimer = setTimeout(() => (toast = null), 5000);
  }

  async function undoToast() {
    const action = toast?.undo;
    toast = null;
    await action?.();
  }

  // Actions -----------------------------------------------------------------

  const add = (title: string, due: string, priority: number, time: string | null) =>
    tasks.add(title, due, priority, time).then(() => {});
  const setPriority = (task: Task, priority: number) => tasks.setPriority(task.id, priority).then(() => {});

  async function complete(task: Task) {
    // The last open task of the day: time to celebrate.
    const last = todayTasks.length === 1 && todayTasks[0].id === task.id && overdue.length === 0;
    await tasks.complete(task.id);
    showToast(t("toast.completed"), () => tasks.reopen(task.id));
    if (last) celebrating = true;
  }

  const reopen = (task: Task) => tasks.reopen(task.id);

  async function toggleDone() {
    if (!prefs.settings) return;
    const res = await settingsApi.save({ ...$state.snapshot(prefs.settings), panelShowDone: !showDone });
    prefs.settings = res.settings;
  }

  async function remove(task: Task) {
    await tasks.remove(task.id);
    if (view !== "history") showToast(t("toast.deleted"), () => tasks.add(task.title, task.dueDate, task.priority, task.dueTime).then(() => {}));
  }

  async function move(task: Task, due: string) {
    await tasks.reschedule(task.id, due);
    if (task.dueDate === today && due !== today) {
      showToast(t("toast.movedTomorrow"), () => tasks.reschedule(task.id, today).then(() => {}));
    }
  }

  const rename = (task: Task, title: string) => tasks.rename(task.id, title);

  async function redo(task: Task) {
    await tasks.redo(task.id);
    showToast(t("toast.redo"));
  }

  async function bringAllOverdue() {
    for (const task of overdue) await tasks.reschedule(task.id, today);
  }

  // Drag and drop reordering of today's list ---------------------------------

  let dragId = $state<number | null>(null);

  function onDragStart(e: DragEvent, task: Task) {
    dragId = task.id;
    e.dataTransfer?.setData("text/plain", String(task.id));
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }

  function onDragOver(e: DragEvent, over: Task) {
    e.preventDefault();
    if (dragId === null || dragId === over.id) return;
    const from = todayTasks.findIndex((x) => x.id === dragId);
    const to = todayTasks.findIndex((x) => x.id === over.id);
    if (from < 0 || to < 0) return;
    const next = [...todayTasks];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    todayTasks = next;
  }

  async function onDrop(e: DragEvent) {
    e.preventDefault();
    if (dragId === null) return;
    dragId = null;
    await tasks.reorder(todayTasks.map((x) => x.id));
  }

  // Window ------------------------------------------------------------------

  async function setView(v: View) {
    view = v;
    await tick();
    if (v === "today") addInput?.focus();
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape" && !(e.target instanceof HTMLInputElement && e.target.value)) app.hidePanel();
    if ((e.metaKey || e.ctrlKey) && e.key === ",") app.openSettings();
    if ((e.metaKey || e.ctrlKey) && ["1", "2", "3"].includes(e.key)) {
      setView((["today", "upcoming", "history"] as View[])[Number(e.key) - 1]);
    }
  }

  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  function onSearch() {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(refresh, 150);
  }

  // Height follows the content, up to ~80 % of the screen (capped in Rust).
  let content: HTMLElement | undefined = $state();
  let inner: HTMLElement | undefined = $state();
  let lastFit = 0;

  function fit() {
    if (!content || !inner) return;
    const wanted = Math.ceil(window.innerHeight - content.clientHeight + inner.offsetHeight + 16);
    if (Math.abs(wanted - lastFit) < 2) return;
    lastFit = wanted;
    app.fitPanel(wanted);
  }

  $effect(() => {
    if (!inner) return;
    const ro = new ResizeObserver(() => fit());
    ro.observe(inner);
    return () => ro.disconnect();
  });

  onMount(() => {
    initPrefs();
    refresh();
    onTasksChanged(refresh);
    onPanelShown(async () => {
      await refresh();
      if (view === "today") addInput?.focus();
    });
  });
</script>

<svelte:window onkeydown={onKey} />

{#each [true, false] as fromLeft (fromLeft)}
  <div
    class="grip"
    class:west={fromLeft}
    class:east={!fromLeft}
    aria-hidden="true"
    onpointerdown={(e) => resizeStart(fromLeft, e)}
    onpointermove={resizeMove}
    onpointerup={resizeEnd}
    onpointercancel={resizeEnd}
  ></div>
{/each}

<main class="card">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header onpointerdown={headerDrag}>
    <div class="heading">
      <h1>{t("today")}</h1>
      <p class="date">{longDate(today, prefs.lang)}</p>
    </div>
    <div class="tools">
      {#if todayTasks.length > 0}
        <span class="pill">{t("panel.remaining", { n: todayTasks.length })}</span>
      {:else if completedToday > 0}
        <span class="pill ok"><Icon name="check" size={12} stroke={3} /> {t("panel.allDone")}</span>
      {/if}
      <button class="icon-btn" title={t("settings")} aria-label={t("settings")} onclick={() => app.openSettings()}>
        <Icon name="settings" size={17} />
      </button>
      <button class="icon-btn" title={t("close")} aria-label={t("close")} onclick={() => app.hidePanel()}>
        <Icon name="x" size={17} />
      </button>
    </div>
  </header>

  <nav class="tabs" aria-label="Views">
    <button class:active={view === "today"} onclick={() => setView("today")}>
      <Icon name="list" size={15} />{t("today")}
      {#if todayTasks.length}<span class="count">{todayTasks.length}</span>{/if}
    </button>
    <button class:active={view === "upcoming"} onclick={() => setView("upcoming")}>
      <Icon name="calendar" size={15} />{t("upcoming")}
      {#if upcoming.length}<span class="count muted">{upcoming.length}</span>{/if}
    </button>
    <button class:active={view === "history"} onclick={() => setView("history")}>
      <Icon name="history" size={15} />{t("history")}
    </button>
  </nav>

  <section class="content scroll" bind:this={content}>
    <div bind:this={inner}>
    {#if view === "today"}
      <div class="sticky add-row">
        <AddTask placeholder={t("add.placeholder")} onadd={add} bind:input={addInput} bind:open={composing} />
        {#if !composing}
          <button
            bind:this={sortBtn}
            class="sort-btn"
            class:active={sort !== "manual"}
            title={`${t("sort.title")} · ${t(`sort.${sort}`)}`}
            aria-label={t("sort.title")}
            aria-haspopup="menu"
            aria-expanded={sortOpen}
            onclick={() => (sortOpen = !sortOpen)}
          >
            <Icon name="sort" size={16} />
          </button>
        {/if}
      </div>

      {#if overdue.length > 0}
        <div class="group overdue">
          <div class="group-head">
            <span><Icon name="alert" size={13} /> {t("overdue.title")}</span>
            <button class="link" onclick={bringAllOverdue}>{t("overdue.bringAll")}</button>
          </div>
          {#each overdue as task (task.id)}
            <TaskRow {task} mode="overdue" oncomplete={complete} ondelete={remove} onmove={move} onpriority={setPriority} />
          {/each}
        </div>
      {/if}

      {#if todayTasks.length === 0}
        {#if completedToday > 0}
          <EmptyState icon="check" tone="success" title={t("empty.done.title")} body={t("empty.done.body")} />
        {:else}
          <EmptyState icon="bubble" title={t("empty.today.title")} body={t("empty.today.body")} />
        {/if}
      {:else}
        <div class="list" role="list">
          {#each sortedToday as task (task.id)}
            <div
              role="listitem"
              draggable={sort === "manual"}
              ondragstart={(e) => onDragStart(e, task)}
              ondragover={(e) => onDragOver(e, task)}
              ondrop={onDrop}
              ondragend={() => (dragId = null)}
            >
              <TaskRow
                {task}
                mode="today"
                reorderable={sort === "manual"}
                dragging={dragId === task.id}
                oncomplete={complete}
                onrename={rename}
                onpriority={setPriority}
                ondelete={remove}
                onmove={move}
              />
            </div>
          {/each}
        </div>
      {/if}
      {#if doneToday.length > 0}
        <div class="done-section">
          <button class="done-toggle" onclick={toggleDone} aria-expanded={showDone}>
            <span class="done-icon"><Icon name="check" size={11} stroke={3.2} /></span>
            <span>{t("panel.doneToday")}</span>
            <span class="count ok">{doneToday.length}</span>
            <span class="spacer"></span>
            <span class="link">{showDone ? t("panel.hideDone") : t("panel.showDone")}</span>
            <span class="chev" class:open={showDone}><Icon name="chevronRight" size={14} /></span>
          </button>
          {#if showDone}
            <div class="done-list">
              {#each doneToday as task (task.id)}
                <TaskRow {task} mode="doneToday" onreopen={reopen} ondelete={remove} />
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    {:else if view === "upcoming"}
      <div class="sticky add-row">
        <AddTask placeholder={t("add.placeholderUpcoming")} defaultOffset={1} onadd={add} bind:open={composing} />
        {#if !composing}
          <button
            bind:this={sortBtn}
            class="sort-btn"
            class:active={sort !== "manual"}
            title={`${t("sort.title")} · ${t(`sort.${sort}`)}`}
            aria-label={t("sort.title")}
            aria-haspopup="menu"
            aria-expanded={sortOpen}
            onclick={() => (sortOpen = !sortOpen)}
          >
            <Icon name="sort" size={16} />
          </button>
        {/if}
      </div>
      {#if upcoming.length === 0}
        <EmptyState icon="calendar" title={t("empty.upcoming.title")} body={t("empty.upcoming.body")} />
      {:else}
        {#each upcomingGroups as group (group.day)}
          <div class="group">
            <div class="group-head"><span>{dayLabel(group.day, prefs.lang, today)}</span></div>
            {#each group.items as task (task.id)}
              <TaskRow {task} mode="upcoming" oncomplete={complete} onrename={rename} ondelete={remove} onmove={move} onpriority={setPriority} />
            {/each}
          </div>
        {/each}
      {/if}
    {:else}
      <div class="sticky">
        <label class="search">
          <Icon name="search" size={15} />
          <input bind:value={search} oninput={onSearch} placeholder={t("history.search")} />
        </label>
      </div>
      {#if history.length === 0}
        {#if search}
          <EmptyState icon="search" title={t("empty.search", { q: search })} />
        {:else}
          <EmptyState icon="history" title={t("empty.history.title")} body={t("empty.history.body")} />
        {/if}
      {:else}
        {#each historyGroups as group (group.day)}
          <div class="group">
            <div class="group-head"><span>{dayLabel(group.day, prefs.lang, today)}</span></div>
            {#each group.items as task (task.id)}
              <TaskRow {task} mode="history" ondelete={remove} onredo={redo} />
            {/each}
          </div>
        {/each}
      {/if}
    {/if}
    </div>
  </section>

  {#if celebrating}
    <Celebration name={prefs.settings?.userName ?? ""} onclose={() => (celebrating = false)} />
  {/if}

  {#if toast}
    <div class="toast" role="status">
      <span>{toast.text}</span>
      {#if toast.undo}<button onclick={undoToast}>{t("toast.undo")}</button>{/if}
    </div>
  {/if}
</main>

{#if sortOpen && sortBtn}
  <OptionMenu
    anchor={sortBtn}
    label={t("sort.title")}
    value={sort}
    options={SORTS.map((v) => ({ value: v, label: t(`sort.${v}`) }))}
    onpick={setSort}
    onclose={() => (sortOpen = false)}
  />
{/if}

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
    overflow: hidden;
  }

  .grip {
    position: fixed;
    top: 20px;
    bottom: 20px;
    /* 8px of transparent margin + 6px over the card's edge. */
    width: 14px;
    z-index: 50;
    cursor: ew-resize;
  }
  .grip.west {
    left: 0;
  }
  .grip.east {
    right: 0;
  }

  .add-row {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }
  .add-row > :global(:first-child) {
    flex: 1;
    min-width: 0;
  }
  .sort-btn {
    flex: none;
    width: 44px;
    height: 44px;
    display: grid;
    place-items: center;
    border-radius: var(--radius);
    background: var(--surface);
    border: 1px solid transparent;
    color: var(--text-2);
    transition:
      border-color 0.15s,
      color 0.15s;
  }
  .sort-btn:hover {
    border-color: var(--border);
    color: var(--text);
  }
  .sort-btn.active {
    color: var(--accent);
    background: var(--accent-soft);
  }

  .card {
    position: relative;
    margin: 8px;
    height: calc(100vh - 16px);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-xl);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: 0 6px 18px rgba(31, 22, 74, 0.16);
    overflow: hidden;
    animation: enter 0.18s var(--ease);
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 16px 12px 8px 18px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .date {
    margin: 1px 0 0;
    color: var(--muted);
    font-size: 12.5px;
  }
  .tools {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-right: 6px;
    padding: 3px 9px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--accent);
    background: var(--accent-soft);
    white-space: nowrap;
  }
  .pill.ok {
    color: var(--success);
    background: var(--success-soft);
  }

  .tabs {
    display: flex;
    gap: 4px;
    margin: 4px 14px 10px;
    padding: 3px;
    border-radius: var(--radius);
    background: var(--surface);
  }
  .tabs button {
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 30px;
    border-radius: 9px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-2);
    transition:
      background 0.15s,
      color 0.15s,
      box-shadow 0.15s;
  }
  .tabs button:hover {
    color: var(--text);
  }
  .tabs button.active {
    background: var(--bg-elevated);
    color: var(--text);
    box-shadow: var(--shadow-sm);
  }
  .count {
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 999px;
    background: var(--badge);
    color: #fff;
    font-size: 11px;
    font-weight: 700;
    line-height: 18px;
  }
  .count.muted {
    background: var(--surface-2);
    color: var(--text-2);
  }

  .content {
    flex: 1;
    padding: 0 10px 16px;
  }
  .sticky {
    position: sticky;
    top: 0;
    z-index: 5;
    padding: 0 4px 8px;
    background: var(--bg-elevated);
  }

  .group {
    margin-top: 6px;
  }

  .done-section {
    margin-top: 10px;
    border-top: 1px solid var(--border);
    padding-top: 6px;
  }
  .done-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 34px;
    padding: 0 8px 0 10px;
    border-radius: var(--radius-sm, 8px);
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-2);
  }
  .done-toggle:hover {
    background: var(--hover);
  }
  .done-icon {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    color: #fff;
    background: var(--success);
  }
  .count.ok {
    color: var(--success);
    background: color-mix(in srgb, var(--success) 14%, transparent);
  }
  .spacer {
    flex: 1;
  }
  .done-toggle .link {
    font-weight: 500;
    color: var(--muted);
  }
  .chev {
    display: grid;
    color: var(--muted);
    transition: transform 0.18s var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .done-list {
    margin-top: 2px;
    animation: enter 0.18s var(--ease);
  }
  .group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px 4px;
    font-size: 11.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
  }
  .group-head span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .overdue {
    margin: 2px 2px 8px;
    border-radius: var(--radius);
    background: var(--warning-soft);
    padding-bottom: 4px;
  }
  .overdue .group-head {
    color: var(--warning);
  }
  .link {
    font-size: 11.5px;
    font-weight: 600;
    text-transform: none;
    letter-spacing: 0;
    color: var(--accent);
  }
  .link:hover {
    text-decoration: underline;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 12px;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--muted);
    border: 1px solid transparent;
  }
  .search:focus-within {
    background: var(--bg);
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .search input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
  }

  .toast {
    position: absolute;
    left: 50%;
    bottom: 14px;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 9px 10px 9px 14px;
    border-radius: var(--radius);
    background: #17151f;
    color: #fff;
    font-size: 13px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
    white-space: nowrap;
    animation: toast 0.22s var(--ease-spring);
  }
  :global([data-theme="dark"]) .toast {
    background: #f3f2f8;
    color: #17151f;
  }
  .toast button {
    font-weight: 600;
    color: #a99dff;
    padding: 2px 6px;
    border-radius: var(--radius-xs);
  }
  :global([data-theme="dark"]) .toast button {
    color: var(--accent);
  }
  @keyframes toast {
    from {
      opacity: 0;
      transform: translate(-50%, 8px);
    }
  }
</style>
