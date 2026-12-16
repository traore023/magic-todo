<script lang="ts" generics="T extends string | number">
  let {
    value = $bindable(),
    options,
    onchange,
    fill = false,
  }: {
    value: T;
    options: { value: T; label: string }[];
    onchange?: () => void;
    /** Take the whole row and share it between the options. */
    fill?: boolean;
  } = $props();
</script>

<div class="seg" class:fill role="radiogroup">
  {#each options as opt (opt.value)}
    <button
      type="button"
      role="radio"
      aria-checked={value === opt.value}
      class:active={value === opt.value}
      onclick={() => {
        value = opt.value;
        onchange?.();
      }}
    >
      {opt.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: var(--surface);
    border: 1px solid var(--border);
  }
  .seg.fill {
    display: flex;
    width: 100%;
  }
  .fill button {
    flex: 1 1 0;
    padding: 0 6px;
  }
  button {
    height: 28px;
    padding: 0 12px;
    border-radius: 7px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-2);
    white-space: nowrap;
    transition:
      background 0.15s,
      color 0.15s;
  }
  button:hover {
    color: var(--text);
  }
  button.active {
    background: var(--bg-elevated);
    color: var(--text);
    box-shadow: var(--shadow-sm);
  }
</style>
