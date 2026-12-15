<script lang="ts">
  // The add field. At rest it is a one-line bar; a click, or the first key
  // typed into it, opens the composer in place: a larger text area, then the
  // priority, the day and an optional time, all one click away.
  // Enter adds the task at once, Escape or a click outside closes.
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import DatePicker from "./DatePicker.svelte";
  import { t, prefs } from "$lib/prefs.svelte";
  import { addDays, dayLabel, shortDayLabel, todayISO } from "$lib/dates";
  import { PRIORITY_SHORT_KEY, parsePriority, type Priority } from "$lib/priority";

  let {
    defaultOffset = 0,
    placeholder,
    onadd,
    input = $bindable(),
  }: {
    /** 0 = today, 1 = tomorrow. */
    defaultOffset?: number;
    placeholder: string;
    onadd: (title: string, dueDate: string, priority: Priority, time: string | null) => void | Promise<void>;
    input?: HTMLInputElement;
  } = $props();

  const defaultDay = () => addDays(todayISO(), defaultOffset);

  let open = $state(false);
  let title = $state("");
  let priority = $state<Priority>(0);
  // svelte-ignore state_referenced_locally
  let due = $state(defaultDay());
  let time = $state("");
  let pickerOpen = $state(false);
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
    title = seed;
    open = true;
    await tick();
    area?.focus();
    area?.setSelectionRange(area.value.length, area.value.length);
    autosize();
  }

  async function collapse(refocus = false) {
    open = false;
    pickerOpen = false;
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
    if (e.key === "Escape" && !pickerOpen) {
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
  <div class="bar">
    <span class="plus"><Icon name="plus" size={16} stroke={2.4} /></span>
    <input
      bind:this={input}
      {placeholder}
      aria-haspopup="dialog"
      oninput={onBarInput}
      onkeydown={onBarKey}
      onpointerdown={(e) => {
        e.preventDefault();
        expand();
      }}
    />
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div bind:this={root} class="composer" role="dialog" aria-label={t("compose.title")} tabindex="-1" onkeydown={onComposerKey}>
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
      <div class="pills" role="radiogroup" aria-label={t("priority")}>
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
        <label class="pill time" class:on={!!time}>
          <Icon name="clock" size={13} />
          <input type="time" bind:value={time} aria-label={t("compose.time")} />
        </label>
      </div>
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

  .composer {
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
  textarea {
    width: 100%;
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

  .dot {
    width: 10px;
    height: 10px;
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

  .pill.time {
    padding-right: 6px;
    cursor: pointer;
  }
  .pill.time input {
    border: 0;
    outline: none;
    background: transparent;
    color: inherit;
    font: inherit;
    width: 6.2em;
  }
  .pill.time input::-webkit-calendar-picker-indicator {
    display: none;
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
