// A soft bell chime generated with the Web Audio API (no sound file needed).
// Three gentle arpeggios that start almost silent and swell, then fade out.

export function playChime(): () => void {
  const Ctx = window.AudioContext ?? (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (!Ctx) return () => {};
  const ctx = new Ctx();
  void ctx.resume();

  const t0 = ctx.currentTime + 0.1;
  const master = ctx.createGain();
  master.gain.setValueAtTime(0.0001, t0);
  master.gain.exponentialRampToValueAtTime(0.3, t0 + 6); // rise slowly
  master.gain.setValueAtTime(0.3, t0 + 7.5);
  master.gain.exponentialRampToValueAtTime(0.0001, t0 + 10); // fade out
  master.connect(ctx.destination);

  // C major add9, warm and calm: C5 E5 G5 D6.
  const notes = [523.25, 659.25, 783.99, 1174.66];

  function bell(freq: number, at: number) {
    for (const [ratio, level] of [
      [1, 0.6],
      [2, 0.12],
      [3.01, 0.05],
    ] as const) {
      const osc = ctx.createOscillator();
      const env = ctx.createGain();
      osc.type = "sine";
      osc.frequency.value = freq * ratio;
      env.gain.setValueAtTime(0.0001, at);
      env.gain.exponentialRampToValueAtTime(level, at + 0.02);
      env.gain.exponentialRampToValueAtTime(0.0001, at + 2.4);
      osc.connect(env).connect(master);
      osc.start(at);
      osc.stop(at + 2.5);
    }
  }

  for (let round = 0; round < 3; round++) {
    notes.forEach((f, i) => bell(f, t0 + round * 2.6 + i * 0.32));
  }

  const close = () => {
    if (ctx.state !== "closed") ctx.close().catch(() => {});
  };
  const timer = setTimeout(close, 11_000);
  return () => {
    clearTimeout(timer);
    close();
  };
}
