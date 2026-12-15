<script lang="ts">
  let { checked = $bindable(false), label, onchange }: { checked?: boolean; label: string; onchange?: () => void } =
    $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="toggle"
  class:on={checked}
  onclick={() => {
    checked = !checked;
    onchange?.();
  }}
>
  <span class="knob"></span>
</button>

<style>
  .toggle {
    flex: none;
    position: relative;
    width: 40px;
    height: 24px;
    border-radius: 999px;
    background: var(--border-strong);
    transition: background 0.2s var(--ease);
  }
  .toggle.on {
    background: var(--accent);
  }
  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
    transition: transform 0.22s var(--ease-spring);
  }
  .on .knob {
    transform: translateX(16px);
  }
</style>
