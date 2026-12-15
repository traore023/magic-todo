<script lang="ts" module>
  export type TourSection = "bubble" | "reminders" | "breaks" | "schedule";
</script>

<script lang="ts">
  // First-launch welcome: asks for a first name, then walks through the main
  // settings, switching the page behind as it goes. Can be replayed from About.
  import { t } from "$lib/prefs.svelte";
  import { LANGS, LANG_NAMES, type StringKey } from "$lib/i18n";
  import type { Settings } from "$lib/types";

  let {
    s = $bindable(),
    save,
    goto,
    onclose,
  }: {
    s: Settings;
    save: () => void;
    goto: (section: TourSection) => void;
    onclose: () => void;
  } = $props();

  const stops: { section: TourSection; title: StringKey; body: StringKey }[] = [
    { section: "bubble", title: "tour.bubble.title", body: "tour.bubble.body" },
    { section: "reminders", title: "tour.reminders.title", body: "tour.reminders.body" },
    { section: "breaks", title: "tour.breaks.title", body: "tour.breaks.body" },
    { section: "schedule", title: "tour.schedule.title", body: "tour.schedule.body" },
  ];

  // 0 = welcome, 1..stops.length = tour, last = done.
  let step = $state(0);
  // svelte-ignore state_referenced_locally
  let name = $state(s.userName);
  const last = stops.length + 1;

  function go(next: number) {
    step = next;
    if (step >= 1 && step <= stops.length) goto(stops[step - 1].section);
  }

  function start() {
    s.userName = name.trim();
    save();
    go(1);
  }

  function focus(el: HTMLInputElement) {
    el.focus();
  }
</script>

{#if step === 0 || step === last}
  <div class="backdrop">
    <div class="modal" role="dialog" aria-modal="true" aria-labelledby="welcome-title">
      <img class="logo" src="/logo.png" alt="" width="76" height="76" />
      {#if step === 0}
        <h1 id="welcome-title">{t("welcome.title")}</h1>
        <p class="lead">{t("welcome.body")}</p>

        <form
          onsubmit={(e) => {
            e.preventDefault();
            start();
          }}
        >
          <label for="welcome-name">{t("welcome.nameLabel")}</label>
          <input
            id="welcome-name"
            class="input"
            maxlength="40"
            placeholder={t("welcome.namePlaceholder")}
            bind:value={name}
            use:focus
          />
          <p class="hint">{t("welcome.nameHint")}</p>

          <div class="row">
            <select class="input" bind:value={s.language} onchange={save} aria-label={t("s.language")}>
              <option value="system">{t("s.language.system")}</option>
              {#each LANGS as code (code)}
                <option value={code}>{LANG_NAMES[code]}</option>
              {/each}
            </select>
            <button type="submit" class="btn primary">{t("welcome.start")}</button>
          </div>
        </form>
        <button class="skip" onclick={onclose}>{t("tour.skip")}</button>
      {:else}
        <h1 id="welcome-title">{t("tour.done.title", { name: s.userName })}</h1>
        <p class="lead">{t("tour.done.body")}</p>
        <div class="row end">
          <button class="btn" onclick={() => go(stops.length)}>{t("tour.back")}</button>
          <button class="btn primary" onclick={onclose}>{t("tour.finish")}</button>
        </div>
      {/if}
    </div>
  </div>
{:else}
  {@const stop = stops[step - 1]}
  <div class="coach" role="dialog" aria-labelledby="coach-title">
    <div class="coach-head">
      <span class="steps">{t("tour.step", { n: step, total: stops.length })}</span>
      <button class="skip" onclick={onclose}>{t("tour.skip")}</button>
    </div>
    <h2 id="coach-title">{t(stop.title)}</h2>
    <p>{t(stop.body)}</p>
    <div class="dots" aria-hidden="true">
      {#each stops as _, i (i)}<span class:on={i === step - 1}></span>{/each}
    </div>
    <div class="row end">
      <button class="btn" onclick={() => go(step - 1)}>{t("tour.back")}</button>
      <button class="btn primary" onclick={() => go(step + 1)}>{t("tour.next")}</button>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    padding: 24px;
    background: color-mix(in srgb, var(--bg) 55%, transparent);
    backdrop-filter: blur(10px);
    animation: fade 0.25s var(--ease);
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  .modal {
    width: min(440px, 100%);
    padding: 30px 30px 22px;
    border-radius: 22px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-card);
    text-align: center;
    animation: rise 0.35s var(--ease-spring, ease);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(12px) scale(0.98);
    }
  }
  .logo {
    border-radius: 26%;
    box-shadow: 0 10px 28px rgba(124, 58, 237, 0.4);
  }
  h1 {
    margin: 18px 0 6px;
    font-size: 22px;
    letter-spacing: -0.02em;
  }
  .lead {
    margin: 0 0 22px;
    color: var(--text-2);
    line-height: 1.5;
  }
  form {
    text-align: left;
  }
  label {
    display: block;
    margin-bottom: 6px;
    font-weight: 600;
  }
  form > .input {
    width: 100%;
    height: 40px;
    font-size: 15px;
  }
  .hint {
    margin: 6px 0 18px;
    font-size: 12px;
    color: var(--muted);
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .row select {
    flex: 1;
    cursor: pointer;
  }
  .row.end {
    justify-content: flex-end;
  }
  .skip {
    margin-top: 14px;
    font-size: 12.5px;
    color: var(--muted);
  }
  .skip:hover {
    color: var(--text);
  }

  .coach {
    position: fixed;
    right: 24px;
    bottom: 24px;
    z-index: 100;
    width: 320px;
    padding: 16px 18px 14px;
    border-radius: 18px;
    background: var(--bg-elevated);
    border: 1px solid var(--accent-ring);
    box-shadow:
      0 0 0 4px var(--accent-soft),
      var(--shadow-card);
    animation: rise 0.3s var(--ease-spring, ease);
  }
  .coach-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .coach .skip {
    margin: 0;
  }
  .steps {
    font-size: 11.5px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .coach h2 {
    margin: 8px 0 4px;
    font-size: 16px;
  }
  .coach p {
    margin: 0 0 12px;
    color: var(--text-2);
    line-height: 1.5;
  }
  .dots {
    display: flex;
    gap: 5px;
    margin-bottom: 12px;
  }
  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--border-strong);
    transition: width 0.2s var(--ease);
  }
  .dots span.on {
    width: 18px;
    border-radius: 3px;
    background: var(--accent);
  }
</style>
