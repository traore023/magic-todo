<script lang="ts">
  import { onMount } from "svelte";
  import { breaks } from "$lib/api";
  import { initPrefs, t } from "$lib/prefs.svelte";
  import { formatCountdown } from "$lib/dates";
  import type { BreakInfo } from "$lib/types";

  let info = $state<BreakInfo | null>(null);
  let remaining = $state(0);
  let finished = $state(false);
  let endsAt = 0;

  const progress = $derived(info ? 1 - remaining / info.durationSecs : 0);

  function end(snooze: boolean) {
    breaks.end(snooze);
  }

  onMount(() => {
    initPrefs();
    let timer: ReturnType<typeof setInterval> | undefined;
    breaks.info().then((i) => {
      info = i;
      endsAt = Date.now() + i.durationSecs * 1000;
      remaining = i.durationSecs;
      timer = setInterval(() => {
        remaining = Math.max(0, (endsAt - Date.now()) / 1000);
        if (remaining <= 0 && !finished) {
          finished = true;
          clearInterval(timer);
          // Only the main screen closes the break, to avoid racing calls.
          if (i.primary) setTimeout(() => end(false), 4000);
        }
      }, 250);
    });
    return () => clearInterval(timer);
  });
</script>

<main class:finished>
  <div class="orb" aria-hidden="true">
    <svg viewBox="0 0 200 200">
      <circle class="track" cx="100" cy="100" r="92" />
      <circle class="ring" cx="100" cy="100" r="92" style:stroke-dashoffset={578 * (1 - progress)} />
    </svg>
    <div class="breath"></div>
    <div class="time">{finished ? "✓" : formatCountdown(remaining)}</div>
  </div>

  {#if finished}
    <h1>{t("break.doneTitle")}</h1>
    <p>{t("break.doneBody")}</p>
    {#if info?.primary}
      <div class="actions">
        <button class="primary" onclick={() => end(false)}>{t("break.resume")}</button>
      </div>
    {/if}
  {:else}
    <h1>{t("break.title")}</h1>
    <p>{t("break.body")}</p>
    <p class="breathe">{t("break.breathe")}</p>
    {#if info?.primary}
      <div class="actions">
        <button onclick={() => end(true)}>{t("break.snooze", { n: info.snoozeMin })}</button>
        {#if info.allowSkip}
          <button class="ghost" onclick={() => end(false)}>{t("break.skip")}</button>
        {/if}
      </div>
    {/if}
  {/if}
</main>

<style>
  :global(html),
  :global(body) {
    background: #07060b !important;
    color: #f3f2f8;
    overflow: hidden;
  }

  main {
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 24px;
    background: radial-gradient(ellipse at 50% 40%, rgba(109, 93, 252, 0.16), transparent 60%), #07060b;
    animation: fade-in 1.2s ease;
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  .orb {
    position: relative;
    width: 240px;
    height: 240px;
    display: grid;
    place-items: center;
    margin-bottom: 40px;
  }
  .orb svg {
    position: absolute;
    inset: 0;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 3;
  }
  .track {
    stroke: rgba(255, 255, 255, 0.08);
  }
  .ring {
    stroke: #8b7dff;
    stroke-linecap: round;
    stroke-dasharray: 578;
    transition: stroke-dashoffset 0.3s linear;
  }
  .finished .ring {
    stroke: #22c55e;
  }
  .breath {
    position: absolute;
    width: 150px;
    height: 150px;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, rgba(255, 255, 255, 0.25), transparent 60%),
      linear-gradient(135deg, #6d5dfc, #a855f7);
    box-shadow: 0 0 80px rgba(109, 93, 252, 0.5);
    animation: breathe 8s ease-in-out infinite;
    opacity: 0.85;
  }
  .finished .breath {
    animation: none;
    background: linear-gradient(135deg, #16a34a, #22c55e);
    box-shadow: 0 0 80px rgba(34, 197, 94, 0.45);
  }
  @keyframes breathe {
    0%,
    100% {
      transform: scale(0.82);
    }
    50% {
      transform: scale(1.05);
    }
  }
  .time {
    position: relative;
    font-size: 40px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
    color: #fff;
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.3);
  }

  h1 {
    margin: 0 0 12px;
    font-size: 34px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  p {
    margin: 0;
    max-width: 520px;
    font-size: 17px;
    line-height: 1.55;
    color: rgba(243, 242, 248, 0.72);
  }
  .breathe {
    margin-top: 18px;
    font-size: 14px;
    color: rgba(243, 242, 248, 0.45);
    animation: breathe-text 8s ease-in-out infinite;
  }
  @keyframes breathe-text {
    0%,
    100% {
      opacity: 0.35;
    }
    50% {
      opacity: 0.8;
    }
  }

  .actions {
    display: flex;
    gap: 12px;
    margin-top: 44px;
  }
  .actions button {
    height: 42px;
    padding: 0 22px;
    border-radius: 999px;
    font-weight: 600;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.14);
    color: #fff;
    transition: background 0.2s;
  }
  .actions button:hover {
    background: rgba(255, 255, 255, 0.18);
  }
  .actions .ghost {
    background: transparent;
    border-color: transparent;
    color: rgba(255, 255, 255, 0.55);
  }
  .actions .ghost:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.06);
  }
  .actions .primary {
    background: linear-gradient(135deg, #6d5dfc, #a855f7);
    border-color: transparent;
  }
</style>
