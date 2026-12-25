// Small, soft sounds made on the spot, so there are no files to fetch. Always
// quieter than the voice, and over before it says anything that matters.
const sounds = () => {
  let ctx;
  /** A wooden bar being struck. */
  const strike = (pitch, after = 0, loud = 0.1) => {
    const at = ctx.currentTime + after;
    for (const [times, share, long] of [
      [1, 1, 0.45],
      [4, 0.22, 0.09],
    ]) {
      const bar = new OscillatorNode(ctx, { frequency: pitch * times });
      const level = new GainNode(ctx, { gain: 0 });
      level.gain.setValueAtTime(0, at);
      level.gain.linearRampToValueAtTime(loud * share, at + 0.006);
      level.gain.exponentialRampToValueAtTime(0.0001, at + long);
      bar.connect(level).connect(ctx.destination);
      bar.start(at);
      bar.stop(at + long);
    }
  };
  /** A pitch that slides, like a drip or a spring. */
  const slide = (from, to, long, loud) => {
    const at = ctx.currentTime;
    const tone = new OscillatorNode(ctx, { frequency: from });
    tone.frequency.exponentialRampToValueAtTime(to, at + long);
    const level = new GainNode(ctx, { gain: 0 });
    level.gain.setValueAtTime(0, at);
    level.gain.linearRampToValueAtTime(loud, at + 0.008);
    level.gain.exponentialRampToValueAtTime(0.0001, at + long);
    tone.connect(level).connect(ctx.destination);
    tone.start(at);
    tone.stop(at + long);
  };
  /** Paper being turned. */
  const paper = () => {
    const at = ctx.currentTime;
    const noise = new AudioBuffer({
      length: ctx.sampleRate * 0.22,
      sampleRate: ctx.sampleRate,
    });
    const data = noise.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    const band = new BiquadFilterNode(ctx, { type: "bandpass", Q: 0.8 });
    band.frequency.setValueAtTime(900, at);
    band.frequency.exponentialRampToValueAtTime(3200, at + 0.2);
    const level = new GainNode(ctx, { gain: 0 });
    level.gain.setValueAtTime(0, at);
    level.gain.linearRampToValueAtTime(0.05, at + 0.07);
    level.gain.linearRampToValueAtTime(0, at + 0.21);
    const sheet = new AudioBufferSourceNode(ctx, { buffer: noise });
    sheet.connect(band).connect(level).connect(ctx.destination);
    sheet.start(at);
  };
  // Five notes that sound well in any order.
  const SCALE = [523, 587, 659, 784, 880];

  const play = {
    tap: () => slide(340, 560, 0.07, 0.06),
    hop: () => slide(240, 620, 0.16, 0.07),
    page: paper,
    door: () => [392, 523].forEach((p, i) => strike(p, i * 0.11, 0.08)),
    right: () => [523, 659, 784].forEach((p, i) => strike(p, i * 0.08)),
    end: () =>
      [523, 659, 784, 1047].forEach((p, i) => strike(p, i * 0.12, 0.09)),
    step: (n) => strike(SCALE[n % SCALE.length]),
  };
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) ctx?.suspend();
  });
  return (name, n) => {
    if (document.querySelector(".calm")) return;
    try {
      ctx ??= new AudioContext();
      if (ctx.state !== "running") ctx.resume();
      play[name](n);
    } catch {
      // Without sounds, everything still works.
    }
  };
};
