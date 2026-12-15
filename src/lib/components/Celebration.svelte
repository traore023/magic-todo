<script lang="ts">
  // Full-panel celebration shown when the last task of the day is checked.
  import { t } from "$lib/prefs.svelte";
  import Mascot from "./Mascot.svelte";

  let { name = "", onclose }: { name?: string; onclose: () => void } = $props();

  const COLORS = ["#6d5dfc", "#a855f7", "#ff4d5e", "#22c55e", "#facc15", "#38bdf8"];
  const pieces = Array.from({ length: 70 }, (_, i) => ({
    left: Math.random() * 100,
    delay: Math.random() * 0.9,
    duration: 2.2 + Math.random() * 1.8,
    drift: (Math.random() - 0.5) * 120,
    spin: 360 + Math.random() * 720,
    color: COLORS[i % COLORS.length],
    round: i % 3 === 0,
  }));
</script>

<div class="overlay" role="dialog" aria-modal="true" aria-label={t("celebrate.title", { name })}>
  <div class="confetti" aria-hidden="true">
    {#each pieces as p, i (i)}
      <span
        class:round={p.round}
        style:left="{p.left}%"
        style:background={p.color}
        style:animation-delay="{p.delay}s"
        style:animation-duration="{p.duration}s"
        style:--drift="{p.drift}px"
        style:--spin="{p.spin}deg"
      ></span>
    {/each}
  </div>

  <div class="card">
    <Mascot mood="happy" size={110} />
    <h2>{t("celebrate.title", { name })}</h2>
    <p>{t("celebrate.body")}</p>
    <button class="btn primary" onclick={onclose}>{t("celebrate.close")}</button>
  </div>
</div>

<style>
  .overlay {
    position: absolute;
    inset: 0;
    z-index: 20;
    display: grid;
    place-items: center;
    padding: 20px;
    border-radius: inherit;
    overflow: hidden;
    background: color-mix(in srgb, var(--bg) 70%, transparent);
    backdrop-filter: blur(6px);
    animation: fade 0.3s ease;
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    text-align: center;
    padding: 22px 22px 18px;
    border-radius: 20px;
    background: var(--bg-elevated);
    box-shadow: 0 18px 50px rgba(20, 10, 60, 0.25);
    animation: pop 0.5s var(--ease-spring, ease);
  }
  @keyframes pop {
    from {
      transform: scale(0.7);
      opacity: 0;
    }
  }
  h2 {
    margin: 8px 0 0;
    font-size: 22px;
    letter-spacing: -0.02em;
    background: linear-gradient(135deg, #6d5dfc, #a855f7);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  p {
    margin: 0 0 12px;
    max-width: 250px;
    color: var(--text-2);
    line-height: 1.45;
  }
  .confetti span {
    position: absolute;
    top: -12px;
    width: 7px;
    height: 12px;
    border-radius: 2px;
    animation: fall linear forwards;
  }
  .confetti span.round {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  @keyframes fall {
    to {
      transform: translate(var(--drift), 620px) rotate(var(--spin));
      opacity: 0.2;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .confetti {
      display: none;
    }
  }
</style>
