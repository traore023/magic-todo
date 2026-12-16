<script lang="ts">
  import { onMount } from "svelte";
  import { breaks } from "$lib/api";
  import { initPrefs, prefs, t } from "$lib/prefs.svelte";
  import { formatCountdown } from "$lib/dates";
  import { NUDGE_AFTER, pickNudge, pickQuote, templateOf } from "$lib/quotes";
  import { playChime } from "$lib/chime";
  import Mascot from "$lib/components/Mascot.svelte";
  import type { BreakInfo, BreakOutcome } from "$lib/types";

  const LAST_KEY = "magictodo.lastBreakQuote";

  let info = $state<BreakInfo | null>(null);
  let remaining = $state(0);
  let finished = $state(false);
  let quote = $state("");
  let endsAt = 0;

  const name = $derived(prefs.settings?.userName ?? "");
  const progress = $derived(info ? 1 - remaining / info.durationSecs : 0);

  // Today's breaks, as one number per outcome (a list gets unreadable past a few).
  const COUNT_KEY = { taken: "break.count.taken", snoozed: "break.count.snoozed", skipped: "break.count.skipped" } as const;
  const counts = $derived.by(() => {
    const c = { taken: 0, snoozed: 0, skipped: 0 };
    for (const b of info?.history ?? []) c[b.outcome ?? "skipped"]++;
    return (Object.keys(c) as (keyof typeof c)[]).filter((k) => c[k] > 0).map((k) => ({ key: k, n: c[k] }));
  });

  function end(outcome: BreakOutcome) {
    breaks.end(outcome);
  }


  onMount(() => {
    let timer: ReturnType<typeof setInterval> | undefined;
    let stopChime = () => {};

    Promise.all([initPrefs(), breaks.info()]).then(([settings, i]) => {
      info = i;
      if (i.skippedStreak >= NUDGE_AFTER) {
        quote = pickNudge(prefs.lang, settings.userName, i.skippedStreak);
      } else {
        quote = pickQuote(prefs.lang, settings.userName, new Date(), Math.random, localStorage.getItem(LAST_KEY));
        localStorage.setItem(LAST_KEY, templateOf(prefs.lang, quote, settings.userName) ?? "");
      }
      if (i.sound && i.primary) stopChime = playChime();

      endsAt = Date.now() + i.durationSecs * 1000;
      remaining = i.durationSecs;
      timer = setInterval(() => {
        remaining = Math.max(0, (endsAt - Date.now()) / 1000);
        if (remaining <= 0 && !finished) {
          finished = true;
          clearInterval(timer);
          // Only the main screen closes the break, to avoid racing calls.
          if (i.primary) setTimeout(() => end("taken"), 5000);
        }
      }, 250);
    });
    return () => {
      clearInterval(timer);
      stopChime();
    };
  });
</script>

<main class:finished>
  <div class="stage" aria-hidden="true">
    <svg class="ring" viewBox="0 0 200 200">
      <circle class="track" cx="100" cy="100" r="94" />
      <circle class="bar" cx="100" cy="100" r="94" style:stroke-dashoffset={590.6 * (1 - progress)} />
    </svg>
    <div class="glow"></div>
    <div class="mascot"><Mascot mood={finished ? "happy" : "rest"} size={150} /></div>
  </div>

  <div class="time">{finished ? "" : formatCountdown(remaining)}</div>

  {#if finished}
    <h1>{t("break.doneTitle")}</h1>
    <p>{t("break.doneBody", { name })}</p>
    {#if info?.primary}
      <div class="actions">
        <button class="primary" onclick={() => end("taken")}>{t("break.resume")}</button>
      </div>
    {/if}
  {:else}
    <h1>{quote}</h1>
    <p>{t("break.body")}</p>
    <p class="breathe">{t("break.breathe")}</p>
    {#if info?.primary}
      <div class="actions">
        <button onclick={() => end("snoozed")}>{t("break.snooze", { n: info.snoozeMin })}</button>
        <button class="ghost" onclick={() => end("skipped")}>{t("break.continue")}</button>
      </div>
    {/if}
  {/if}

  <footer>
    {#if counts.length > 0}
      <div class="counts" aria-label={t("break.history")}>
        <span class="label">{t("break.history")}</span>
        {#each counts as c (c.key)}
          <span class="count"><strong>{c.n}</strong> {t(COUNT_KEY[c.key], { n: c.n })}</span>
        {/each}
      </div>
    {/if}
    <p class="background">{t("break.background")}</p>
  </footer>
</main>

<style>
  :global(html),
  :global(body) {
    background: #07060b !important;
    color: #f3f2f8;
    overflow: hidden;
  }

  main {
    position: relative;
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    /* Room at the bottom so the footer never covers the buttons. */
    padding: 24px 24px 120px;
    background:
      radial-gradient(ellipse at 50% 38%, rgba(109, 93, 252, 0.18), transparent 60%),
      #07060b;
    animation: fade-in 1.6s ease;
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  .stage {
    position: relative;
    width: 250px;
    height: 250px;
    display: grid;
    place-items: center;
  }
  .ring {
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
  .bar {
    stroke: #8b7dff;
    stroke-linecap: round;
    stroke-dasharray: 590.6;
    transition: stroke-dashoffset 0.3s linear;
  }
  .finished .bar {
    stroke: #22c55e;
  }
  .glow {
    position: absolute;
    width: 190px;
    height: 190px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(109, 93, 252, 0.28), transparent 70%);
    animation: glow 8s ease-in-out infinite;
  }
  .finished .glow {
    background: radial-gradient(circle, rgba(34, 197, 94, 0.28), transparent 70%);
  }
  @keyframes glow {
    50% {
      transform: scale(1.15);
      opacity: 0.7;
    }
  }
  .mascot {
    position: relative;
    margin-top: 18px;
  }

  .time {
    min-height: 44px;
    margin: 14px 0 22px;
    font-size: 36px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.03em;
    color: rgba(255, 255, 255, 0.92);
  }

  h1 {
    margin: 0 0 12px;
    max-width: 760px;
    font-size: 32px;
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: -0.02em;
    text-wrap: balance;
  }
  p {
    margin: 0;
    max-width: 560px;
    font-size: 17px;
    line-height: 1.55;
    color: rgba(243, 242, 248, 0.7);
  }
  .breathe {
    margin-top: 16px;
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
      opacity: 0.85;
    }
  }

  .actions {
    display: flex;
    gap: 12px;
    margin-top: 40px;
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
    color: rgba(255, 255, 255, 0.78);
  }
  .actions .ghost:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.06);
  }
  footer {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 26px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 0 24px;
  }
  .counts {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: baseline;
    gap: 6px 22px;
    font-size: 14px;
    color: rgba(243, 242, 248, 0.55);
  }
  .counts .label {
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: rgba(243, 242, 248, 0.35);
  }
  .counts strong {
    font-size: 16px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: rgba(243, 242, 248, 0.9);
  }
  .background {
    max-width: 720px;
    font-size: 12.5px;
    color: rgba(243, 242, 248, 0.35);
  }

  .actions .primary {
    background: linear-gradient(135deg, #6d5dfc, #a855f7);
    border-color: transparent;
  }
</style>
