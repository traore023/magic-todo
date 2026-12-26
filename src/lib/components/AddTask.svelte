<script lang="ts">
  // The add field. At rest it is a one-line bar; a click, or the first key
  // typed into it, opens the composer in place: a larger text area, then the
  // priority, the day and an optional time, all one click away.
  // Enter adds the task at once, Escape or a click outside closes.
  // Closing never loses what was typed: the draft (text, priority, day, time)
  // stays in the bar and is saved locally, so reopening picks up where it was.
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import DatePicker from "./DatePicker.svelte";
  import TimePicker from "./TimePicker.svelte";
  import { t, prefs } from "$lib/prefs.svelte";
  import { addDays, dayLabel, shortDayLabel, todayISO } from "$lib/dates";
  import { PRIORITY_SHORT_KEY, parsePriority, type Priority } from "$lib/priority";

  let {
    defaultOffset = 0,
    placeholder,
    onadd,
    input = $bindable(),
    open = $bindable(false),
  }: {
    /** 0 = today, 1 = tomorrow. */
    defaultOffset?: number;
    placeholder: string;
    onadd: (title: string, dueDate: string, priority: Priority, time: string | null) => void | Promise<void>;
    input?: HTMLInputElement;
    /** True while the composer is open. */
    open?: boolean;
  } = $props();

  const defaultDay = () => addDays(todayISO(), defaultOffset);

  // svelte-ignore state_referenced_locally
  const DRAFT_KEY = `magic-todo:draft:${defaultOffset}`;

  type Draft = { title: string; priority: Priority; due: string; time: string };

  function loadDraft(): Draft {
    const empty: Draft = { title: "", priority: 0, due: defaultDay(), time: "" };
    try {
      const raw = localStorage.getItem(DRAFT_KEY);
      if (!raw) return empty;
      const d = JSON.parse(raw) as Partial<Draft>;
      // A day chosen in the past (a draft left overnight) falls back to the default.
      const due = typeof d.due === "string" && d.due >= defaultDay() ? d.due : empty.due;
      return {
        title: typeof d.title === "string" ? d.title : "",
        priority: ([0, 1, 2, 3] as const).includes(d.priority as Priority) ? (d.priority as Priority) : 0,
        due,
        time: typeof d.time === "string" ? d.time : "",
      };
    } catch {
      return empty;
    }
  }

  const initial = loadDraft();
  let title = $state(initial.title);
  let priority = $state<Priority>(initial.priority);
  let due = $state(initial.due);
  let time = $state(initial.time);
  const hasDraft = $derived(title.trim().length > 0);

  // Keep the draft on disk as it is typed; nothing is stored once it is empty.
  $effect(() => {
    const draft: Draft = { title, priority, due, time };
    try {
      if (!draft.title && !draft.priority && !draft.time && draft.due === defaultDay()) {
        localStorage.removeItem(DRAFT_KEY);
      } else {
        localStorage.setItem(DRAFT_KEY, JSON.stringify(draft));
      }
    } catch {
      // Storage unavailable: the draft still lives in memory.
    }
  });
  let pickerOpen = $state(false);
  let timeOpen = $state(false);
  let timeChip: HTMLButtonElement | undefined = $state();
  let root: HTMLDivElement | undefined = $state();
  let area: HTMLTextAreaElement | undefined = $state();
  let dateChip: HTMLButtonElement | undefined = $state();

  const today = $derived(todayISO());
  const tomorrow = $derived(addDays(today, 1));
  const customDay = $derived(due !== today && due !== tomorrow);
  const customLabel = $derived(shortDayLabel(due, prefs.lang));
  // "!1", "!2" or "!3" typed in the text wins over the buttons.
  const typed = $derived(parsePriority(title).priority);
  const shown = $derived<Priority>(typed ?? priority);
  const ready = $derived(parsePriority(title.trim()).title.length > 0);

  async function expand(seed = "") {
    if (open) return;
    // Reopening continues the draft; a key typed into the bar is appended to it.
    if (seed) title += seed;
    open = true;
    await tick();
    area?.focus();
    area?.setSelectionRange(area.value.length, area.value.length);
    autosize();
  }

  async function collapse(refocus = false) {
    open = false;
    pickerOpen = false;
    timeOpen = false;
    if (refocus) {
      await tick();
      input?.focus();
    }
  }

  function reset() {
    title = "";
    priority = 0;
    time = "";
    due = defaultDay();
  }

  function discard() {
    reset();
    input?.focus();
  }

  async function submit() {
    const parsed = parsePriority(title.trim());
    if (!parsed.title) return;
    const p = parsed.priority ?? priority;
    const day = due;
    const at = time || null;
    reset();
    await onadd(parsed.title, day, p, at);
    // Stay open for the next one: adding several tasks in a row is common.
    await tick();
    area?.focus();
    autosize();
  }

  function onAreaKey(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      submit();
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      collapse(true);
    }
  }

  function onComposerKey(e: KeyboardEvent) {
    if (e.key === "Escape" && !pickerOpen && !timeOpen) {
      e.stopPropagation();
      collapse(true);
    }
  }

  function autosize() {
    if (!area) return;
    area.style.height = "auto";
    area.style.height = `${Math.min(area.scrollHeight, 120)}px`;
  }

  function pickPriority(p: Priority) {
    priority = p;
    if (typed !== null) title = parsePriority(title).title;
    area?.focus();
  }

  // A key typed into the resting bar opens the composer with that text.
  function onBarInput(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const seed = el.value;
    el.value = "";
    if (seed) expand(seed);
  }

  function onBarKey(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      expand();
    }
  }

  // Close on a click outside (the date picker lives on <body>, so it counts as inside).
  $effect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      const target = e.target as Element;
      if (root?.contains(target) || target.closest?.(".picker")) return;
      collapse();
    };
    document.addEventListener("pointerdown", outside, true);
    return () => document.removeEventListener("pointerdown", outside, true);
  });
</script>

{#if !open}
  <div class="bar" class:draft={hasDraft}>
    <span class="plus"><Icon name={hasDraft ? "pencil" : "plus"} size={16} stroke={hasDraft ? 2 : 2.4} /></span>
    <input
      bind:this={input}
      placeholder={hasDraft ? title.replace(/\s+/g, " ").trim() : placeholder}
      title={hasDraft ? t("compose.draft") : undefined}
      aria-haspopup="dialog"
      oninput={onBarInput}
      onkeydown={onBarKey}
      onpointerdown={(e) => {
        e.preventDefault();
        expand();
      }}
    />
    {#if hasDraft}
      <button
        type="button"
        class="discard icon-btn"
        title={t("compose.discard")}
        aria-label={t("compose.discard")}
        onclick={discard}
      >
        <Icon name="x" size={14} />
      </button>
    {/if}
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div bind:this={root} class="composer" role="dialog" aria-label={t("compose.title")} tabindex="-1" onkeydown={onComposerKey}>
    <button type="button" class="close icon-btn" title={t("compose.cancel")} aria-label={t("compose.cancel")} onclick={() => collapse(true)}>
      <Icon name="x" size={16} />
    </button>
    <textarea
      bind:this={area}
      bind:value={title}
      {placeholder}
      rows="2"
      maxlength="500"
      oninput={autosize}
      onkeydown={onAreaKey}
    ></textarea>

    <div class="group">
      <span class="label">{t("priority")}</span>
      <div class="pills prios" role="radiogroup" aria-label={t("priority")}>
        {#each [0, 1, 2, 3] as const as p (p)}
          <button
            type="button"
            class="pill prio p{p}"
            class:on={shown === p}
            role="radio"
            aria-checked={shown === p}
            onclick={() => pickPriority(p)}
          >
            <span class="dot"></span>{t(PRIORITY_SHORT_KEY[p])}
          </button>
        {/each}
      </div>
    </div>

    <div class="group">
      <span class="label">{t("compose.day")}</span>
      <div class="pills">
        {#if defaultOffset === 0}
          <button type="button" class="pill" class:on={due === today} onclick={() => (due = today)}>{t("today")}</button>
        {/if}
        <button type="button" class="pill" class:on={due === tomorrow} onclick={() => (due = tomorrow)}>{dayLabel(tomorrow, prefs.lang)}</button>
        <button
          bind:this={dateChip}
          type="button"
          class="pill"
          class:on={customDay}
          aria-haspopup="dialog"
          aria-expanded={pickerOpen}
          onclick={() => (pickerOpen = !pickerOpen)}
        >
          <Icon name="calendar" size={13} />
          {customDay ? customLabel.date : t("add.pickDate")}
        </button>
      </div>
      {#if pickerOpen && dateChip}
        <DatePicker
          anchor={dateChip}
          value={due}
          min={defaultOffset ? tomorrow : today}
          onpick={(day) => (due = day)}
          onclose={() => {
            pickerOpen = false;
            area?.focus();
          }}
        />
      {/if}
    </div>

    <div class="group">
      <span class="label">{t("compose.time")}</span>
      <div class="pills">
        <button type="button" class="pill" class:on={!time} onclick={() => (time = "")}>{t("compose.noTime")}</button>
        <button
          bind:this={timeChip}
          type="button"
          class="pill"
          class:on={!!time}
          aria-haspopup="dialog"
          aria-expanded={timeOpen}
          onclick={() => (timeOpen = !timeOpen)}
        >
          <Icon name="clock" size={13} />
          {time || t("compose.pickTime")}
        </button>
      </div>
      {#if timeOpen && timeChip}
        <TimePicker
          anchor={timeChip}
          value={time}
          onpick={(v) => (time = v)}
          onclose={() => {
            timeOpen = false;
            area?.focus();
          }}
        />
      {/if}
    </div>

    <div class="footer">
      <span class="hint">{t("compose.hint")}</span>
      <button type="button" class="btn ghost" onclick={() => collapse(true)}>{t("compose.cancel")}</button>
      <button type="button" class="btn primary" disabled={!ready} onclick={submit}>{t("compose.add")}</button>
    </div>
  </div>
{/if}

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 44px;
    padding: 0 12px;
    border-radius: var(--radius);
    background: var(--surface);
    border: 1px solid transparent;
    cursor: text;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .bar:hover {
    border-color: var(--border);
  }
  .plus {
    color: var(--accent);
    display: grid;
  }
  .bar input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: transparent;
    height: 100%;
    cursor: text;
  }
  .bar input::placeholder {
    color: var(--muted);
  }
  /* A draft reads as real text, so it is obvious the typing was kept. */
  .bar.draft {
    border-color: var(--accent-ring);
  }
  .bar.draft input::placeholder {
    color: var(--text);
    text-overflow: ellipsis;
  }
  .discard {
    flex: none;
    width: 24px;
    height: 24px;
    color: var(--muted);
  }
  .discard:hover {
    color: var(--text);
  }

  .composer {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
    border-radius: var(--radius);
    background: var(--bg);
    border: 1px solid var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
    outline: none;
    animation: grow 0.16s var(--ease);
  }
  @keyframes grow {
    from {
      opacity: 0.4;
      transform: scaleY(0.92);
      transform-origin: top;
    }
  }
  .close {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 28px;
    height: 28px;
    color: var(--muted);
  }
  .close:hover {
    color: var(--text);
  }
  textarea {
    width: 100%;
    padding-right: 30px;
    min-height: 48px;
    resize: none;
    border: 0;
    outline: none;
    background: transparent;
    font: inherit;
    font-size: 15px;
    line-height: 1.4;
    color: var(--text);
  }
  textarea::placeholder {
    color: var(--muted);
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 999px;
    font-size: 12.5px;
    color: var(--text-2);
    background: var(--surface);
    border: 1px solid var(--border);
    white-space: nowrap;
    transition:
      background 0.12s,
      border-color 0.12s,
      color 0.12s;
  }
  .pill:hover {
    border-color: var(--border-strong);
    color: var(--text);
  }
  .pill.on {
    color: var(--accent);
    border-color: var(--accent-ring);
    background: var(--accent-soft);
    font-weight: 500;
  }

  /* The four priorities always fit on one line, side by side. */
  .prios {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
  }
  .prios .pill {
    justify-content: center;
    gap: 5px;
    padding: 0 4px;
    font-size: 12px;
    min-width: 0;
    overflow: hidden;
  }
  .dot {
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
  }
  .prio.p3 .dot {
    border-color: var(--prio-high);
  }
  .prio.p2 .dot {
    border-color: var(--prio-medium);
  }
  .prio.p1 .dot {
    border-color: var(--prio-low);
  }
  .prio.p3.on {
    color: var(--prio-high);
    border-color: var(--prio-high);
    background: var(--prio-high-soft);
  }
  .prio.p2.on {
    color: var(--prio-medium);
    border-color: var(--prio-medium);
    background: var(--prio-medium-soft);
  }
  .prio.p1.on {
    color: var(--prio-low);
    border-color: var(--prio-low);
    background: var(--prio-low-soft);
  }
  .prio.on .dot {
    background: currentColor;
    border-color: currentColor;
  }
  .prio.p0.on {
    color: var(--text);
    border-color: var(--border-strong);
    background: var(--surface);
  }


  .footer {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .hint {
    flex: 1;
    font-size: 11.5px;
    color: var(--muted);
  }
  .btn {
    height: 30px;
    padding: 0 12px;
    border-radius: var(--radius-xs);
    font-size: 13px;
    font-weight: 500;
  }
  .btn.ghost {
    color: var(--text-2);
  }
  .btn.ghost:hover {
    background: var(--surface);
  }
  .btn.primary {
    color: #fff;
    background: var(--gradient);
  }
  .btn.primary:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
