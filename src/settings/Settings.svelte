<script lang="ts">
  import { onMount, tick } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { app, breaks, onSettingsChanged, settings as api } from "$lib/api";
  import { initPrefs, prefs, t, tl } from "$lib/prefs.svelte";
  import { accelFromEvent, formatAccel } from "$lib/shortcut";
  import type { AppInfo, Settings } from "$lib/types";
  import Icon, { type IconName } from "$lib/components/Icon.svelte";
  import Field from "$lib/components/Field.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import Segmented from "$lib/components/Segmented.svelte";
  import Welcome from "./Welcome.svelte";
  import { LANGS, LANG_NAMES, type StringKey } from "$lib/i18n";

  type Section = "general" | "bubble" | "tasks" | "reminders" | "breaks" | "schedule" | "data" | "about";
  const sections: { id: Section; icon: IconName; key: StringKey }[] = [
    { id: "general", icon: "sliders", key: "s.general" },
    { id: "bubble", icon: "bubble", key: "s.bubble" },
    { id: "tasks", icon: "list", key: "s.tasks" },
    { id: "reminders", icon: "bell", key: "s.reminders" },
    { id: "breaks", icon: "coffee", key: "s.breaks" },
    { id: "schedule", icon: "clock", key: "s.schedule" },
    { id: "data", icon: "database", key: "s.data" },
    { id: "about", icon: "info", key: "s.about" },
  ];

  let section = $state<Section>("general");
  let s = $state<Settings | null>(null);
  let info = $state<AppInfo | null>(null);
  let status = $state<{ kind: "saved" | "warning" | "info"; text: string } | null>(null);
  let statusTimer: ReturnType<typeof setTimeout> | undefined;
  let recording = $state(false);
  let touring = $state(false);

  function endTour() {
    touring = false;
    section = "general";
    if (s && !s.onboarded) {
      s.onboarded = true;
      save();
    }
  }
  let fileInput: HTMLInputElement | undefined = $state();

  function flash(kind: "saved" | "warning" | "info", text: string, ms = 2200) {
    clearTimeout(statusTimer);
    status = { kind, text };
    statusTimer = setTimeout(() => (status = null), ms);
  }

  // Every change is saved right away (debounced) — no "Save" button to forget.
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let saving = false;
  function save() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      if (!s) return;
      saving = true;
      try {
        const res = await api.save($state.snapshot(s) as Settings);
        s = res.settings;
        if (res.warning) flash("warning", res.warning, 5000);
        else flash("saved", t("s.saved"));
      } catch (e) {
        flash("warning", String(e), 5000);
      } finally {
        saving = false;
      }
    }, 200);
  }

  // Presets -----------------------------------------------------------------

  const sizePresets = [
    { value: 36, key: "s.bubble.small" },
    { value: 52, key: "s.bubble.medium" },
    { value: 68, key: "s.bubble.large" },
  ] as const;

  const widthPresets = [
    { value: 340, key: "s.panel.compact" },
    { value: 380, key: "s.panel.normal" },
    { value: 460, key: "s.panel.wide" },
    { value: 560, key: "s.panel.wider" },
  ] as const;

  // Nothing shorter than a focus session: breaks start at 25 minutes,
  // reminders at 30. The same floors are enforced by the backend.
  const BREAK_PRESETS = [25, 60, 120, 180, 240];
  const REMINDER_PRESETS = [30, 60, 120, 180, 240];
  const BREAK_MIN = BREAK_PRESETS[0];
  const REMINDER_MIN = REMINDER_PRESETS[0];

  const presetLabels: Record<number, StringKey> = {
    25: "s.min25",
    30: "s.min30",
    60: "s.hour1",
    120: "s.hour2",
    180: "s.hour3",
    240: "s.hour4",
  };

  function intervalOptions(presets: number[]) {
    return [
      ...presets.map((min) => ({ value: String(min), label: t(presetLabels[min]) })),
      { value: "custom", label: t("s.custom") },
    ];
  }

  const presetOf = (min: number, presets: number[]) => (presets.includes(min) ? String(min) : "custom");

  let reminderPreset = $state("120");
  let breakPreset = $state("120");

  function syncPresets() {
    if (!s) return;
    reminderPreset = presetOf(s.reminderIntervalMin, REMINDER_PRESETS);
    breakPreset = presetOf(s.breakIntervalMin, BREAK_PRESETS);
  }

  function onReminderPreset() {
    if (s && reminderPreset !== "custom") s.reminderIntervalMin = Number(reminderPreset);
    save();
  }
  function onBreakPreset() {
    if (s && breakPreset !== "custom") s.breakIntervalMin = Number(breakPreset);
    save();
  }

  function toggleDay(day: number) {
    if (!s) return;
    s.activeDays = s.activeDays.includes(day) ? s.activeDays.filter((d) => d !== day) : [...s.activeDays, day].sort();
    save();
  }

  // Shortcut recorder --------------------------------------------------------

  function onRecordKey(e: KeyboardEvent) {
    if (!recording || !s) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      recording = false;
      return;
    }
    const accel = accelFromEvent(e);
    if (accel) {
      s.shortcut = accel;
      recording = false;
      save();
    }
  }

  // Data ---------------------------------------------------------------------

  async function exportData() {
    try {
      const path = await app.exportData();
      flash("info", t("s.data.exported", { path }), 7000);
    } catch (e) {
      flash("warning", String(e), 5000);
    }
  }

  // The system's confirm() dialog isn't available in every webview, so the
  // confirmation is part of the page.
  const MAX_IMPORT_BYTES = 50 * 1024 * 1024;
  let pendingImport = $state<File | null>(null);

  function importFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    if (file.size > MAX_IMPORT_BYTES) {
      flash("warning", t("s.data.import.tooLarge"), 6000);
      return;
    }
    pendingImport = file;
  }

  async function confirmImport() {
    const file = pendingImport;
    pendingImport = null;
    if (!file) return;
    try {
      const n = await app.importData(await file.text());
      s = await api.get();
      syncPresets();
      flash("info", t("s.data.imported", { n }), 5000);
    } catch (err) {
      flash("warning", String(err), 6000);
    }
  }

  onMount(() => {
    initPrefs().then(async (loaded) => {
      s = loaded;
      syncPresets();
      touring = !loaded.onboarded;
      // The window starts hidden: show it as soon as the page is built. Not in
      // requestAnimationFrame: a hidden macOS webview pauses frames, which
      // held the window back until the 1.5 s safety net. The window already
      // has the page's background colour, so nothing flashes.
      await tick();
      const win = getCurrentWindow();
      win.show().then(() => win.setFocus());
    });
    app.info().then((i) => (info = i));
    // Follow changes made elsewhere (tray, bubble menu), unless we're saving.
    onSettingsChanged((next) => {
      if (!saving) {
        s = next;
        syncPresets();
      }
    });
  });
</script>

<svelte:window onkeydown={onRecordKey} />

<div class="layout">
  <aside>
    <div class="brand">
      <img src="/icon.png" alt="" width="30" height="30" />
      <span>{t("appName")}</span>
    </div>
    <nav>
      {#each sections as item (item.id)}
        <button class:active={section === item.id} onclick={() => (section = item.id)}>
          <Icon name={item.icon} size={16} />
          {t(item.key)}
        </button>
      {/each}
    </nav>
  </aside>

  <main class="scroll">
    {#if s}
      {#key section}
        <div class="page">
          {#if section === "general"}
            <h2>{t("s.general")}</h2>
            <div class="card">
              <Field label={t("s.name")} hint={t("s.name.hint")}>
                <input
                  class="input name"
                  type="text"
                  maxlength="40"
                  placeholder={t("s.name.placeholder")}
                  bind:value={s.userName}
                  onchange={save}
                />
              </Field>
              <Field label={t("s.language")}>
                <select class="input select" bind:value={s.language} onchange={save}>
                  <option value="system">{t("s.language.system")}</option>
                  {#each LANGS as code (code)}
                    <option value={code}>{LANG_NAMES[code]}</option>
                  {/each}
                </select>
              </Field>
              <Field label={t("s.theme")}>
                <Segmented
                  bind:value={s.theme}
                  onchange={save}
                  options={[
                    { value: "system", label: t("s.theme.system") },
                    { value: "light", label: t("s.theme.light") },
                    { value: "dark", label: t("s.theme.dark") },
                  ]}
                />
              </Field>
              <Field label={t("s.sounds")} hint={t("s.sounds.hint")}>
                <Toggle bind:checked={s.soundsEnabled} label={t("s.sounds")} onchange={save} />
              </Field>
              <Field label={t("s.autostart")} hint={t("s.autostart.hint")}>
                <Toggle bind:checked={s.autostart} label={t("s.autostart")} onchange={save} />
              </Field>
              <Field label={t("s.shortcut")} hint={t("s.shortcut.hint")}>
                <kbd class:recording>
                  {recording ? t("s.shortcut.recording") : formatAccel(s.shortcut) || t("s.shortcut.none")}
                </kbd>
                <button class="btn" onclick={() => (recording = !recording)}>{t("s.shortcut.record")}</button>
                {#if s.shortcut}
                  <button
                    class="icon-btn"
                    title={t("s.shortcut.clear")}
                    aria-label={t("s.shortcut.clear")}
                    onclick={() => {
                      if (s) s.shortcut = "";
                      save();
                    }}><Icon name="x" size={15} /></button
                  >
                {/if}
              </Field>
            </div>
          {:else if section === "bubble"}
            <h2>{t("s.bubble")}</h2>
            <div class="card">
              <Field label={t("s.bubble.visible")} hint={t("s.bubble.visible.hint")}>
                <Toggle bind:checked={s.bubbleVisible} label={t("s.bubble.visible")} onchange={save} />
              </Field>
              <Field label={t("s.bubble.size")} stacked>
                <div class="size-row">
                  <div class="preview" style:--size="{s.bubbleSize}px">
                    <span class="mini" style:opacity={s.bubbleIdleOpacity}>
                      <img src="/bubble.png" alt="" draggable="false" />
                      <span class="mini-badge">3</span>
                    </span>
                  </div>
                  <div class="size-controls">
                    <div class="chips">
                      {#each sizePresets as p (p.value)}
                        <button
                          class="chip"
                          class:active={s.bubbleSize === p.value}
                          onclick={() => {
                            if (s) s.bubbleSize = p.value;
                            save();
                          }}>{t(p.key)}</button
                        >
                      {/each}
                    </div>
                    <div class="range">
                      <input type="range" min="30" max="80" step="1" bind:value={s.bubbleSize} oninput={save} />
                      <span class="value">{s.bubbleSize} px</span>
                    </div>
                  </div>
                </div>
              </Field>
              <Field label={t("s.bubble.opacity")} hint={t("s.bubble.opacity.hint")}>
                <div class="range">
                  <input
                    type="range"
                    min="0.3"
                    max="1"
                    step="0.05"
                    bind:value={s.bubbleIdleOpacity}
                    onchange={save}
                  />
                  <span class="value">{Math.round(s.bubbleIdleOpacity * 100)} %</span>
                </div>
              </Field>
              <Field label={t("s.bubble.snap")} hint={t("s.bubble.snap.hint")}>
                <Toggle bind:checked={s.bubbleSnap} label={t("s.bubble.snap")} onchange={save} />
              </Field>
              <Field label={t("s.bubble.side")} hint={t("s.bubble.side.hint")}>
                <Segmented
                  bind:value={s.bubbleSide}
                  onchange={save}
                  options={[
                    { value: "left", label: t("s.left") },
                    { value: "right", label: t("s.right") },
                  ]}
                />
              </Field>
              <Field label={t("s.panel.width")} hint={t("s.panel.width.hint")}>
                <Segmented
                  bind:value={s.panelWidth}
                  onchange={save}
                  options={widthPresets.map((p) => ({ value: p.value as number, label: t(p.key) }))}
                />
              </Field>
              <Field label={t("s.panel.blur")}>
                <Toggle bind:checked={s.panelHideOnBlur} label={t("s.panel.blur")} onchange={save} />
              </Field>
            </div>
          {:else if section === "tasks"}
            <h2>{t("s.tasks")}</h2>
            <div class="card">
              <Field label={t("s.carry")} hint={t("s.carry.hint")}>
                <Toggle bind:checked={s.carryOver} label={t("s.carry")} onchange={save} />
              </Field>
            </div>
          {:else if section === "reminders"}
            <h2>{t("s.reminders")}</h2>
            <div class="card">
              <Field label={t("s.reminders.enabled")} hint={t("s.reminders.enabled.hint")}>
                <Toggle bind:checked={s.remindersEnabled} label={t("s.reminders.enabled")} onchange={save} />
              </Field>
              <Field label={t("s.frequency")} stacked disabled={!s.remindersEnabled}>
                <Segmented
                  bind:value={reminderPreset}
                  onchange={onReminderPreset}
                  options={intervalOptions(REMINDER_PRESETS)}
                  fill
                />
              </Field>
              {#if reminderPreset === "custom"}
                <Field label={t("s.every")} disabled={!s.remindersEnabled}>
                  <input
                    class="input num"
                    type="number"
                    min={REMINDER_MIN}
                    max="1440"
                    bind:value={s.reminderIntervalMin}
                    onchange={save}
                  />
                  <span class="unit">{t("s.minutes")}</span>
                </Field>
              {/if}
              <Field
                label={t("s.reminders.sound")}
                hint={s.soundsEnabled ? t("s.reminders.sound.hint") : t("s.sounds.off")}
                disabled={!s.remindersEnabled || !s.soundsEnabled}
              >
                <Toggle bind:checked={s.reminderSound} label={t("s.reminders.sound")} onchange={save} />
              </Field>
            </div>
            <p class="note"><Icon name="clock" size={14} /> {t("s.schedule.hint")}</p>
          {:else if section === "breaks"}
            <h2>{t("s.breaks")}</h2>
            <div class="card">
              <Field label={t("s.breaks.enabled")} hint={t("s.breaks.enabled.hint")}>
                <Toggle bind:checked={s.breaksEnabled} label={t("s.breaks.enabled")} onchange={save} />
              </Field>
              <Field label={t("s.frequency")} stacked disabled={!s.breaksEnabled}>
                <Segmented
                  bind:value={breakPreset}
                  onchange={onBreakPreset}
                  options={intervalOptions(BREAK_PRESETS)}
                  fill
                />
              </Field>
              {#if breakPreset === "custom"}
                <Field label={t("s.every")} disabled={!s.breaksEnabled}>
                  <input
                    class="input num"
                    type="number"
                    min={BREAK_MIN}
                    max="1440"
                    bind:value={s.breakIntervalMin}
                    onchange={save}
                  />
                  <span class="unit">{t("s.minutes")}</span>
                </Field>
              {/if}
              <Field label={t("s.breaks.duration")} disabled={!s.breaksEnabled}>
                <input class="input num" type="number" min="1" max="60" bind:value={s.breakDurationMin} onchange={save} />
                <span class="unit">{t("s.min")}</span>
              </Field>
              <Field label={t("s.breaks.snooze")} disabled={!s.breaksEnabled}>
                <input class="input num" type="number" min="1" max="60" bind:value={s.breakSnoozeMin} onchange={save} />
                <span class="unit">{t("s.min")}</span>
              </Field>
              <Field
                label={t("s.breaks.sound")}
                hint={s.soundsEnabled ? t("s.breaks.sound.hint") : t("s.sounds.off")}
                disabled={!s.breaksEnabled || !s.soundsEnabled}
              >
                <Toggle bind:checked={s.breakSound} label={t("s.breaks.sound")} onchange={save} />
              </Field>
            </div>
            <div class="row-actions">
              <button class="btn primary" onclick={() => breaks.start()}>
                <Icon name="coffee" size={15} />
                {t("s.breaks.test")}
              </button>
            </div>
            <p class="note"><Icon name="clock" size={14} /> {t("s.schedule.hint")}</p>
          {:else if section === "schedule"}
            <h2>{t("s.schedule")}</h2>
            <p class="lead">{t("s.schedule.hint")}</p>
            <div class="card">
              <Field label={t("s.schedule.from")}>
                <input class="input time" type="time" bind:value={s.activeStart} onchange={save} />
                <span class="unit">{t("s.schedule.to")}</span>
                <input class="input time" type="time" bind:value={s.activeEnd} onchange={save} />
              </Field>
              <Field label={t("s.schedule.days")}>
                <div class="days">
                  {#each tl("days") as letter, i (i)}
                    <button
                      class="day"
                      class:active={s.activeDays.includes(i + 1)}
                      title={tl("daysLong")[i]}
                      aria-label={tl("daysLong")[i]}
                      aria-pressed={s.activeDays.includes(i + 1)}
                      onclick={() => toggleDay(i + 1)}>{letter}</button
                    >
                  {/each}
                </div>
              </Field>
            </div>
          {:else if section === "data"}
            <h2>{t("s.data")}</h2>
            <div class="card">
              <Field label={t("s.data.export")} hint={t("s.data.export.hint")}>
                <button class="btn" onclick={exportData}><Icon name="download" size={15} />{t("s.data.export")}</button>
              </Field>
              <Field label={t("s.data.import")} hint={t("s.data.import.hint")}>
                <button class="btn" onclick={() => fileInput?.click()}>
                  <Icon name="upload" size={15} />{t("s.data.import")}
                </button>
                <input bind:this={fileInput} type="file" accept=".json,application/json" hidden onchange={importFile} />
              </Field>
              {#if pendingImport}
                <div class="confirm" role="alertdialog" aria-label={t("s.data.import.confirm")}>
                  <Icon name="alert" size={16} />
                  <span class="confirm-text">
                    {t("s.data.import.confirm")}
                    <code>{pendingImport.name}</code>
                  </span>
                  <button class="btn" onclick={() => (pendingImport = null)}>{t("s.data.import.cancel")}</button>
                  <button class="btn danger" onclick={confirmImport}>{t("s.data.import.replace")}</button>
                </div>
              {/if}
              {#if info}
                <Field label={t("s.data.folder")} stacked>
                  <code class="path">{info.dataDir}</code>
                </Field>
              {/if}
            </div>
          {:else if section === "about"}
            <div class="about">
              <img src="/icon.png" alt="" width="88" height="88" />
              <h2>{t("appName")}</h2>
              <p class="tagline">{t("s.about.tagline")}</p>
              {#if info}<p class="muted">{t("s.about.version", { v: info.version })}</p>{/if}
              <p class="muted">{t("s.about.license")}</p>
              <button class="btn" onclick={() => (touring = true)}>{t("s.tour.replay")}</button>
              <button class="btn danger" onclick={() => app.quit()}><Icon name="power" size={15} />{t("s.quit")}</button>
            </div>
          {/if}
        </div>
      {/key}
    {/if}
  </main>

  {#if s && touring}
    <Welcome bind:s {save} goto={(id) => (section = id)} onclose={endTour} />
  {/if}

  {#if status}
    <div class="status {status.kind}" role="status">
      {#if status.kind === "saved"}<Icon name="check" size={14} stroke={3} />{/if}
      {#if status.kind === "warning"}<Icon name="alert" size={14} />{/if}
      <span>{status.text}</span>
    </div>
  {/if}
</div>

<style>
  :global(body) {
    background: var(--bg);
  }
  .layout {
    display: grid;
    grid-template-columns: 220px 1fr;
    height: 100vh;
  }

  aside {
    background: var(--surface);
    border-right: 1px solid var(--border);
    padding: 20px 12px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px;
    font-weight: 700;
    font-size: 16px;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    color: var(--text-2);
    font-weight: 500;
    text-align: left;
    transition:
      background 0.15s,
      color 0.15s;
  }
  nav button:hover {
    background: var(--hover);
    color: var(--text);
  }
  nav button.active {
    background: var(--accent-soft);
    color: var(--accent);
  }

  main {
    padding: 28px 36px 48px;
  }
  .page {
    max-width: 620px;
    animation: in 0.2s var(--ease);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
  h2 {
    margin: 0 0 16px;
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .lead {
    margin: -8px 0 16px;
    color: var(--muted);
  }
  .card {
    padding: 2px 18px;
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-sm);
  }
  .note {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 12px 4px 0;
    font-size: 12.5px;
    color: var(--muted);
  }
  .row-actions {
    margin-top: 14px;
  }

  kbd {
    min-width: 90px;
    height: 32px;
    padding: 0 12px;
    display: inline-grid;
    place-items: center;
    border-radius: var(--radius-sm);
    background: var(--surface);
    border: 1px solid var(--border);
    border-bottom-width: 2px;
    font-family: var(--font);
    font-weight: 600;
    letter-spacing: 0.04em;
  }
  kbd.recording {
    color: var(--accent);
    border-color: var(--accent);
    font-weight: 500;
    letter-spacing: 0;
    animation: pulse 1.2s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      box-shadow: 0 0 0 4px var(--accent-soft);
    }
  }

  .size-row {
    display: flex;
    align-items: center;
    gap: 22px;
    width: 100%;
  }
  .preview {
    flex: none;
    width: 132px;
    height: 132px;
    border-radius: var(--radius);
    background:
      radial-gradient(circle, var(--border) 1px, transparent 1px) 0 0 / 12px 12px,
      var(--surface);
    display: grid;
    place-items: center;
  }
  .mini {
    position: relative;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    transition:
      width 0.2s var(--ease),
      height 0.2s var(--ease),
      opacity 0.2s;
  }
  .mini img {
    width: 100%;
    height: 100%;
    display: block;
    border-radius: inherit;
  }
  .mini-badge {
    position: absolute;
    top: -6%;
    right: -6%;
    width: max(13px, calc(var(--size) * 0.31));
    height: max(13px, calc(var(--size) * 0.31));
    border-radius: 50%;
    background: var(--badge);
    color: #fff;
    font-size: max(9px, calc(var(--size) * 0.22));
    font-weight: 700;
    display: grid;
    place-items: center;
    box-shadow: 0 0 0 1.5px #fff;
  }
  .size-controls {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .chips {
    display: flex;
    gap: 6px;
  }
  .chip {
    height: 30px;
    padding: 0 14px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 12.5px;
    font-weight: 500;
  }
  .chip.active {
    border-color: var(--accent);
    color: var(--accent);
    background: var(--accent-soft);
  }
  .range {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .range input {
    width: 180px;
    accent-color: var(--accent);
  }
  .size-controls .range input {
    flex: 1;
  }
  .value {
    min-width: 52px;
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    font-size: 12.5px;
  }

  .input.num {
    width: 80px;
    text-align: center;
  }
  .input.time {
    width: 110px;
  }
  .unit {
    color: var(--muted);
    font-size: 13px;
  }

  .days {
    display: flex;
    gap: 6px;
  }
  .day {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: var(--surface);
    font-weight: 600;
    font-size: 12.5px;
    color: var(--text-2);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.15s var(--ease-spring);
  }
  .day.active {
    background: var(--gradient);
    border-color: transparent;
    color: #fff;
  }
  .day:active {
    transform: scale(0.92);
  }

  .path {
    display: block;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--surface);
    font-family: var(--font-mono);
    font-size: 12px;
    overflow-wrap: anywhere;
    -webkit-user-select: text;
    user-select: text;
  }

  .confirm {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 4px 0 8px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--danger) 10%, transparent);
    color: var(--text);
  }
  .confirm :global(svg) {
    flex: none;
    color: var(--danger);
  }
  .confirm-text {
    flex: 1;
    min-width: 0;
  }
  .confirm code {
    display: block;
    font-size: 12px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .about {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding-top: 32px;
    gap: 4px;
  }
  .about h2 {
    margin: 12px 0 0;
  }
  .tagline {
    margin: 0 0 8px;
    font-size: 15px;
    color: var(--text-2);
  }
  .muted {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }
  .about .btn {
    margin-top: 24px;
  }

  .status {
    position: fixed;
    right: 20px;
    bottom: 18px;
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 480px;
    padding: 8px 14px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 500;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-card);
    animation: in 0.2s var(--ease);
  }
  .status.saved {
    color: var(--success);
  }
  .status.warning {
    color: var(--warning);
    border-radius: var(--radius);
  }
  .status.info {
    color: var(--text-2);
    border-radius: var(--radius);
  }
  .status span {
    overflow-wrap: anywhere;
  }
  .input.name {
    width: 200px;
  }
  .input.select {
    width: 200px;
    cursor: pointer;
  }
</style>
