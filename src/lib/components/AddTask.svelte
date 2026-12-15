<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, prefs } from "$lib/prefs.svelte";
  import { addDays, dayLabel, todayISO } from "$lib/dates";

  let {
    defaultOffset = 0,
    placeholder,
    onadd,
    input = $bindable(),
  }: {
    /** 0 = today, 1 = tomorrow. */
    defaultOffset?: number;
    placeholder: string;
    onadd: (title: string, dueDate: string) => void | Promise<void>;
    input?: HTMLInputElement;
  } = $props();

  let title = $state("");
  // svelte-ignore state_referenced_locally
  let due = $state(addDays(todayISO(), defaultOffset));
  let menuOpen = $state(false);
  let dateInput: HTMLInputElement | undefined = $state();

  const isDefault = $derived(due === addDays(todayISO(), defaultOffset));

  async function submit(e: Event) {
    e.preventDefault();
    const value = title.trim();
    if (!value) return;
    title = "";
    await onadd(value, due);
    due = addDays(todayISO(), defaultOffset);
  }

  function choose(offset: number) {
    due = addDays(todayISO(), offset);
    menuOpen = false;
    input?.focus();
  }

  function pick() {
    menuOpen = false;
    try {
      dateInput?.showPicker();
    } catch {
      dateInput?.focus();
    }
  }
</script>

<form class="add" onsubmit={submit}>
  <span class="plus"><Icon name="plus" size={16} stroke={2.4} /></span>
  <input bind:this={input} bind:value={title} {placeholder} maxlength="500" />
  <div class="when">
    <button
      type="button"
      class="chip"
      class:custom={!isDefault}
      onclick={() => (menuOpen = !menuOpen)}
      title={t("add.when")}
    >
      <Icon name="calendar" size={13} />
      <span>{dayLabel(due, prefs.lang)}</span>
    </button>
    <input
      bind:this={dateInput}
      class="hidden-date"
      type="date"
      min={todayISO()}
      value={due}
      onchange={(e) => {
        if (e.currentTarget.value) due = e.currentTarget.value;
        input?.focus();
      }}
      tabindex="-1"
    />
    {#if menuOpen}
      <div class="menu" role="menu">
        <button type="button" role="menuitem" onclick={() => choose(0)}>{t("today")}</button>
        <button type="button" role="menuitem" onclick={() => choose(1)}>{dayLabel(addDays(todayISO(), 1), prefs.lang)}</button>
        <button type="button" role="menuitem" onclick={pick}>{t("add.pickDate")}…</button>
      </div>
    {/if}
  </div>
</form>

<style>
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
  input:not(.hidden-date) {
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
    max-width: 150px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chip:hover {
    border-color: var(--border-strong);
  }
  .chip.custom {
    color: var(--accent);
    border-color: var(--accent-ring);
    background: var(--accent-soft);
  }
  .hidden-date {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
  }
  .menu {
    position: absolute;
    right: 0;
    top: calc(100% + 6px);
    z-index: 10;
    min-width: 170px;
    padding: 4px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-card);
    display: flex;
    flex-direction: column;
    animation: drop 0.14s var(--ease);
  }
  .menu button {
    text-align: left;
    padding: 7px 10px;
    border-radius: var(--radius-xs);
  }
  .menu button:hover {
    background: var(--hover);
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }
</style>
