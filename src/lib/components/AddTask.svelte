<script lang="ts">
  import Icon from "./Icon.svelte";
  import DatePicker from "./DatePicker.svelte";
  import PriorityMenu from "./PriorityMenu.svelte";
  import { PRIORITY_KEY, parsePriority, type Priority } from "$lib/priority";
  import { t, prefs } from "$lib/prefs.svelte";
  import { addDays, shortDayLabel, todayISO } from "$lib/dates";

  let {
    defaultOffset = 0,
    placeholder,
    onadd,
    input = $bindable(),
  }: {
    /** 0 = today, 1 = tomorrow. */
    defaultOffset?: number;
    placeholder: string;
    onadd: (title: string, dueDate: string, priority: Priority) => void | Promise<void>;
    input?: HTMLInputElement;
  } = $props();

  let title = $state("");
  // svelte-ignore state_referenced_locally
  let due = $state(addDays(todayISO(), defaultOffset));
  let pickerOpen = $state(false);
  let chip: HTMLButtonElement | undefined = $state();
  let priority = $state<Priority>(0);
  let prioOpen = $state(false);
  let prioChip: HTMLButtonElement | undefined = $state();
  // "!1", "!2" or "!3" typed in the title wins over the menu.
  const typed = $derived(parsePriority(title).priority);
  const shown = $derived<Priority>(typed ?? priority);

  const label = $derived(shortDayLabel(due, prefs.lang));
  const isDefault = $derived(due === addDays(todayISO(), defaultOffset));

  async function submit(e: Event) {
    e.preventDefault();
    const parsed = parsePriority(title.trim());
    const value = parsed.title;
    if (!value) return;
    const p = parsed.priority ?? priority;
    title = "";
    await onadd(value, due, p);
    due = addDays(todayISO(), defaultOffset);
    priority = 0;
  }
</script>

<form class="add" onsubmit={submit}>
  <span class="plus"><Icon name="plus" size={16} stroke={2.4} /></span>
  <input bind:this={input} bind:value={title} {placeholder} maxlength="500" />
  <div class="when">
    <button
      bind:this={prioChip}
      type="button"
      class="chip flag p{shown}"
      class:custom={shown > 0}
      class:open={prioOpen}
      onclick={() => (prioOpen = !prioOpen)}
      title={shown ? t(PRIORITY_KEY[shown]) : `${t("priority.set")} · ${t("priority.hint")}`}
      aria-label={shown ? t(PRIORITY_KEY[shown]) : t("priority.set")}
      aria-haspopup="menu"
      aria-expanded={prioOpen}
    >
      <Icon name="flag" size={13} />
    </button>
    {#if prioOpen && prioChip}
      <PriorityMenu
        anchor={prioChip}
        value={shown}
        onpick={(p) => {
          priority = p;
          if (typed !== null) title = parsePriority(title).title;
          input?.focus();
        }}
        onclose={() => (prioOpen = false)}
      />
    {/if}
    <button
      bind:this={chip}
      type="button"
      class="chip"
      class:custom={!isDefault}
      class:open={pickerOpen}
      onclick={() => (pickerOpen = !pickerOpen)}
      title={t("add.when")}
      aria-haspopup="dialog"
      aria-expanded={pickerOpen}
    >
      <Icon name="calendar" size={13} />
      {#if label.weekday}<span class="weekday">{label.weekday}</span>{/if}
      <span class="date">{label.date}</span>
    </button>
    {#if pickerOpen && chip}
      <DatePicker
        anchor={chip}
        value={due}
        min={todayISO()}
        onpick={(day) => {
          due = day;
          input?.focus();
        }}
        onclose={() => (pickerOpen = false)}
      />
    {/if}
  </div>
</form>

<style>
  .chip.flag.p3 {
    color: var(--prio-high);
  }
  .chip.flag.p2 {
    color: var(--prio-medium);
  }
  .chip.flag.p1 {
    color: var(--prio-low);
  }
  .add {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 44px;
    padding: 0 6px 0 12px;
    border-radius: var(--radius);
    background: var(--surface);
    border: 1px solid transparent;
    transition:
      border-color 0.15s,
      box-shadow 0.15s,
      background 0.15s;
  }
  .add:focus-within {
    background: var(--bg);
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .plus {
    color: var(--accent);
    display: grid;
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: transparent;
    height: 100%;
  }
  input::placeholder {
    color: var(--muted);
  }
  .when {
    position: relative;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 9px;
    border-radius: 999px;
    font-size: 12px;
    color: var(--text-2);
    background: var(--bg);
    border: 1px solid var(--border);
    white-space: nowrap;
    max-width: 170px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chip .date {
    font-weight: 500;
  }
  /* The weekday only shows when the panel is wide enough. */
  .chip .weekday {
    display: none;
    opacity: 0.75;
  }
  @media (min-width: 440px) {
    .chip .weekday {
      display: inline;
    }
    .chip {
      max-width: 230px;
    }
  }
  .chip:hover {
    border-color: var(--border-strong);
  }
  .chip.custom {
    color: var(--accent);
    border-color: var(--accent-ring);
    background: var(--accent-soft);
  }
  .chip.open {
    border-color: var(--accent);
  }
</style>
