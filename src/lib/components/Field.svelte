<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    label,
    hint,
    children,
    stacked = false,
    disabled = false,
  }: { label: string; hint?: string; children: Snippet; stacked?: boolean; disabled?: boolean } = $props();
</script>

<div class="field" class:stacked class:disabled>
  <div class="text">
    <span class="label">{label}</span>
    {#if hint}<span class="hint">{hint}</span>{/if}
  </div>
  <div class="control">{@render children()}</div>
</div>

<style>
  .field {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    padding: 14px 0;
    border-bottom: 1px solid var(--border);
    transition: opacity 0.2s;
  }
  .field:last-child {
    border-bottom: 0;
  }
  .field.stacked {
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
  }
  .field.disabled {
    opacity: 0.45;
    pointer-events: none;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .label {
    font-weight: 500;
  }
  .hint {
    font-size: 12.5px;
    color: var(--muted);
    max-width: 440px;
  }
  .control {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }
  .stacked .control {
    flex-wrap: wrap;
  }
</style>
