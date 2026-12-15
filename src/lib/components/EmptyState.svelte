<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";

  let { icon, title, body, tone = "accent" }: { icon: IconName; title: string; body?: string; tone?: "accent" | "success" } =
    $props();
</script>

<div class="empty">
  <div class="art {tone}"><Icon name={icon} size={26} stroke={2} /></div>
  <p class="title">{title}</p>
  {#if body}<p class="body">{body}</p>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 36px 24px;
    animation: fade 0.3s var(--ease);
  }
  .art {
    width: 60px;
    height: 60px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    margin-bottom: 14px;
    color: var(--accent);
    background: var(--accent-soft);
  }
  .art.success {
    color: var(--success);
    background: var(--success-soft);
  }
  .title {
    margin: 0;
    font-weight: 600;
    font-size: 15px;
  }
  .body {
    margin: 6px 0 0;
    color: var(--muted);
    font-size: 13px;
    max-width: 260px;
  }
  @keyframes fade {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
</style>
