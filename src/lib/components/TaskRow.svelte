<script lang="ts">
  import Icon from "./Icon.svelte";
  import DatePicker from "./DatePicker.svelte";
  import PriorityMenu from "./PriorityMenu.svelte";
  import { PRIORITY_KEY, type Priority } from "$lib/priority";
  import { t, prefs } from "$lib/prefs.svelte";
  import { addDays, dayLabel, timeOf, todayISO } from "$lib/dates";
  import type { Task } from "$lib/types";

  type Mode = "today" | "upcoming" | "overdue" | "history" | "doneToday";

  let {
    task,
    mode,
    oncomplete,
    onrename,
    ondelete,
    onmove,
    onredo,
    onreopen,
    onpriority,
    reorderable = true,
    dragging = false,
  }: {
    task: Task;
    mode: Mode;
    oncomplete?: (t: Task) => void;
    onrename?: (t: Task, title: string) => void;
    ondelete?: (t: Task) => void;
    onmove?: (t: Task, dueDate: string) => void;
    onredo?: (t: Task) => void;
    onreopen?: (t: Task) => void;
    onpriority?: (t: Task, p: Priority) => void;
    /** False when a sort order replaces the user's order. */
    reorderable?: boolean;
    dragging?: boolean;
  } = $props();

  let checking = $state(false);
  let editing = $state(false);
  let draft = $state("");
  let pickerOpen = $state(false);
  let dateBtn: HTMLButtonElement | undefined = $state();

  const done = $derived(mode === "history" || mode === "doneToday");
  const reopenable = $derived(mode === "doneToday");
  // A time already past today shows in orange, like an overdue task.
  const timeLate = $derived.by(() => {
    if (!task.dueTime || mode !== "today") return false;
    const now = new Date();
    const hm = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
    return task.dueTime < hm;
  });
  let prioOpen = $state(false);
  let prioBtn: HTMLButtonElement | undefined = $state();
  const prio = $derived((done ? 0 : task.priority) as Priority);
  const prioLabel = $derived(prio ? t(PRIORITY_KEY[prio]) : "");

  function check() {
    if (checking || done) return;
    checking = true;
    // Let the check animation play before the task leaves the list.
    setTimeout(() => oncomplete?.(task), 420);
  }

  function startEdit() {
    if (done) return;
    draft = task.title;
    editing = true;
  }

  function commitEdit() {
    const title = draft.trim();
    editing = false;
    if (title && title !== task.title) onrename?.(task, title);
  }

  function onEditKey(e: KeyboardEvent) {
    if (e.key === "Enter") commitEdit();
    if (e.key === "Escape") {
      e.stopPropagation();
      editing = false;
    }
  }

  function focusSelect(el: HTMLInputElement) {
    el.focus();
    el.select();
  }

</script>

<div class="row p{prio}" class:checking class:done class:dragging class:picking={pickerOpen || prioOpen} class:done-today={mode === "doneToday"}>
  {#if mode === "today" && reorderable}
    <span class="grip" title={t("task.drag")}><Icon name="grip" size={14} /></span>
  {/if}

  <button
    class="check"
    class:on={checking || done}
    class:reopenable
    onclick={() => (reopenable ? onreopen?.(task) : check())}
    aria-label={reopenable ? t("task.reopen") : [t("task.done"), prioLabel].filter(Boolean).join(" · ")}
    title={reopenable ? t("task.reopen") : done ? "" : [t("task.done"), prioLabel].filter(Boolean).join(" · ")}
    disabled={done && !reopenable}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 12.5l4 4 8-9" /></svg>
  </button>

  <div class="body">
    {#if editing}
      <input
        class="edit"
        bind:value={draft}
        onblur={commitEdit}
        onkeydown={onEditKey}
        use:focusSelect
        maxlength="500"
      />
    {:else}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span class="title" ondblclick={startEdit}>{task.title}</span>
      {#if (task.dueTime && !done) || task.doneAt || mode === "overdue" || (task.carried > 0 && mode === "today")}
        <span class="metas">
          {#if task.dueTime && !done}
            <span class="meta time" class:late={timeLate}><Icon name="clock" size={11} />{task.dueTime}</span>
          {/if}
          {#if (mode === "history" || mode === "doneToday") && task.doneAt}
            <span class="meta">{t("history.doneAt", { time: timeOf(task.doneAt, prefs.lang) })}</span>
          {:else if mode === "overdue"}
            <span class="meta warn">{dayLabel(task.dueDate, prefs.lang)}</span>
          {:else if task.carried > 0 && mode === "today"}
            <span class="meta">{t("task.carried", { n: task.carried })}</span>
          {/if}
        </span>
      {/if}
    {/if}
  </div>

  {#if !editing}
    <div class="actions">
      {#if mode === "today" || mode === "upcoming" || mode === "overdue"}
        <button
          bind:this={prioBtn}
          class="icon-btn flag p{prio}"
          class:active={prioOpen}
          title={t("priority.set")}
          aria-label={t("priority.set")}
          aria-haspopup="menu"
          aria-expanded={prioOpen}
          onclick={() => (prioOpen = !prioOpen)}
        >
          <Icon name="flag" size={15} />
        </button>
      {/if}
      {#if mode === "today"}
        <button class="icon-btn" title={t("task.edit")} aria-label={t("task.edit")} onclick={startEdit}>
          <Icon name="pencil" size={15} />
        </button>
        <button
          class="icon-btn"
          title={t("task.toTomorrow")}
          aria-label={t("task.toTomorrow")}
          onclick={() => onmove?.(task, addDays(todayISO(), 1))}
        >
          <Icon name="arrowRight" size={15} />
        </button>
      {:else if mode === "upcoming" || mode === "overdue"}
        <button
          class="icon-btn"
          title={t("task.toToday")}
          aria-label={t("task.toToday")}
          onclick={() => onmove?.(task, todayISO())}
        >
          <Icon name="arrowLeft" size={15} />
        </button>
        <button
          bind:this={dateBtn}
          class="icon-btn"
          class:active={pickerOpen}
          title={t("add.pickDate")}
          aria-label={t("add.pickDate")}
          aria-haspopup="dialog"
          aria-expanded={pickerOpen}
          onclick={() => (pickerOpen = !pickerOpen)}
        >
          <Icon name="calendar" size={15} />
        </button>
      {:else if mode === "history"}
        <button class="icon-btn" title={t("task.redo")} aria-label={t("task.redo")} onclick={() => onredo?.(task)}>
          <Icon name="redo" size={15} />
        </button>
      {/if}
      <button class="icon-btn del" title={t("task.delete")} aria-label={t("task.delete")} onclick={() => ondelete?.(task)}>
        <Icon name="trash" size={15} />
      </button>
    </div>
  {/if}
  {#if prioOpen && prioBtn}
    <PriorityMenu anchor={prioBtn} value={task.priority} onpick={(p) => onpriority?.(task, p)} onclose={() => (prioOpen = false)} />
  {/if}
  {#if pickerOpen && dateBtn}
    <DatePicker
      anchor={dateBtn}
      value={task.dueDate}
      min={addDays(todayISO(), 1)}
      onpick={(day) => onmove?.(task, day)}
      onclose={() => (pickerOpen = false)}
    />
  {/if}
</div>

<style>
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding: 6px 8px 6px 10px;
    border-radius: var(--radius);
    transition:
      background 0.15s,
      opacity 0.3s var(--ease),
      transform 0.3s var(--ease);
  }
  .row:hover,
  .row:focus-within {
    background: var(--surface);
  }
  .row.dragging {
    opacity: 0.4;
  }
  .row.checking {
    opacity: 0;
    transform: translateX(12px);
    transition-delay: 0.22s;
  }

  .grip {
    position: absolute;
    left: -2px;
    color: var(--muted);
    opacity: 0;
    cursor: grab;
    transition: opacity 0.15s;
  }
  .row:hover .grip {
    opacity: 0.6;
  }

  .check {
    flex: none;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
    display: grid;
    place-items: center;
    transition:
      border-color 0.15s,
      background 0.2s,
      transform 0.2s var(--ease-spring);
  }
  /* Priority: the ring of the checkbox takes its colour, softly filled. */
  .p3 .check:not(.on) {
    border-color: var(--prio-high);
    background: var(--prio-high-soft);
  }
  .p2 .check:not(.on) {
    border-color: var(--prio-medium);
    background: var(--prio-medium-soft);
  }
  .p1 .check:not(.on) {
    border-color: var(--prio-low);
    background: var(--prio-low-soft);
  }
  .flag.p3 {
    color: var(--prio-high);
  }
  .flag.p2 {
    color: var(--prio-medium);
  }
  .flag.p1 {
    color: var(--prio-low);
  }
  .check:hover:not(:disabled) {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .check svg {
    width: 13px;
    height: 13px;
    fill: none;
    stroke: #fff;
    stroke-width: 3.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 22;
    stroke-dashoffset: 22;
    transition: stroke-dashoffset 0.3s var(--ease) 0.05s;
  }
  .check.on {
    border-color: transparent;
    background: var(--gradient);
    transform: scale(1.08);
  }
  .done .check.on {
    background: var(--success);
    transform: none;
    cursor: default;
  }
  .done .check.reopenable {
    cursor: pointer;
  }
  .done .check.reopenable:hover {
    background: var(--surface-2);
    border-color: var(--border-strong);
  }
  .done .check.reopenable:hover svg {
    stroke: var(--muted);
  }
  .check.on svg {
    stroke-dashoffset: 0;
  }

  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .title {
    overflow-wrap: anywhere;
    color: var(--text);
    transition: color 0.2s;
  }
  .checking .title {
    color: var(--muted);
    text-decoration: line-through;
  }
  .done .title {
    color: var(--text-2);
  }
  .done-today .title {
    color: var(--muted);
    text-decoration: line-through;
    text-decoration-color: color-mix(in srgb, var(--success) 70%, transparent);
    text-decoration-thickness: 1.5px;
  }
  .meta {
    font-size: 11.5px;
    color: var(--muted);
  }
  .metas {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
  }
  .meta.time {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-variant-numeric: tabular-nums;
  }
  .meta.late {
    color: var(--warning);
  }
  .meta.warn {
    color: var(--warning);
  }
  .edit {
    width: 100%;
    border: 0;
    outline: none;
    background: var(--surface);
    border-radius: var(--radius-xs);
    padding: 4px 6px;
    margin: -4px -6px;
    box-shadow: 0 0 0 2px var(--accent-soft);
  }

  /* Actions float over the end of the row so titles use the full width. */
  .actions {
    position: absolute;
    right: 6px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    gap: 2px;
    padding-left: 18px;
    background: linear-gradient(to right, transparent, var(--surface) 18px);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.15s;
  }
  .row:hover .actions,
  .row:focus-within .actions {
    opacity: 1;
    pointer-events: auto;
  }
  .icon-btn {
    width: 26px;
    height: 26px;
  }
  .del:hover {
    color: var(--danger);
  }

  .row.picking .actions {
    opacity: 1;
    pointer-events: auto;
  }
</style>
