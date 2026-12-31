// Presses, on every page. A browser's own click is lost if the finger slides a
// little, rests too long, or is not the only one on the glass. Small children do all
// three, and so do quick thumbs on a PIN. Here a finger that lands on something
// counts when it lifts, unless it has gone well away or turned out to be scrolling.
// Keys to type on (`data-now`) count as they are touched, each finger by itself.
const presses = () => {
  const THINGS = "button, .tap";
  /** How far a finger may miss by, and how far it may slide off, in pixels. */
  const [NEAR, SLIP] = [24, 48];
  /** A palm rests for longer than this, in milliseconds. See `data-rest`. */
  const REST = 700;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const held = new Map();
  let ours = false;

  // Nothing can be pressed while a screen is arriving, or just after a press, as
  // small children tap twice and keep tapping. A tap then only gets a soft ring, and
  // puts off the end a little, so that a run of taps never carries on into the next
  // question. `.hold` in base.css is what stops the presses.
  const [AGAIN, ARRIVE, MORE, LONGEST] = [250, 650, 500, 1600];
  let [began, until, waking] = [0, 0, 0];
  const holding = () => performance.now() < until;
  const hold = (ms, afresh) => {
    const now = performance.now();
    if (afresh || !holding()) began = now;
    until = Math.max(
      until,
      Math.min(now + ms, Math.max(began + LONGEST, until)),
    );
    document.documentElement.classList.add("hold");
    clearTimeout(waking);
    waking = setTimeout(function wake() {
      const left = until - performance.now();
      if (left > 0) waking = setTimeout(wake, left);
      else document.documentElement.classList.remove("hold");
    }, until - now);
  };
  window.litHold = hold;
  new MutationObserver((changes) => {
    for (const { target, addedNodes } of changes)
      for (const el of addedNodes)
        if (
          el.nodeType === 1 &&
          (target.matches(".main") ||
            el.matches(".child") ||
            el.querySelector(".child"))
        )
          return hold(ARRIVE, true);
  }).observe(document.body, { childList: true, subtree: true });

  // Resolves once nobody has touched anything for so long.
  let latest = performance.now();
  window.litQuiet = (ms) =>
    new Promise((done) => {
      const look = () => {
        const left = Math.max(latest, asked) + ms - performance.now();
        left > 0 ? setTimeout(look, left) : done(true);
      };
      const asked = performance.now();
      look();
    });

  const live = (el) => el?.closest(".child, .adult") && !el.disabled;
  const under = (target, x, y) => {
    const own = target.closest(THINGS);
    if (own || target.closest("#draw, #paint")) return own;
    // Grown-ups aim, so only their keys are found by a finger that misses.
    if (!target.closest(".child, .keypad")) return;
    for (const far of [NEAR / 2, NEAR])
      for (let a = 0; a < 8; a++) {
        const [dx, dy] = [
          Math.cos((a * Math.PI) / 4),
          Math.sin((a * Math.PI) / 4),
        ];
        const el = document
          .elementFromPoint(x + dx * far, y + dy * far)
          ?.closest(THINGS);
        if (live(el)) return el;
      }
  };

  // Movement is added to whatever the thing is already doing.
  // Somebody behind a ledge moves inside their button, which stays where it is, as
  // what hides the rest of them has to.
  const move = (el, frames, how) => {
    const movers = [...el.querySelectorAll(".mover")];
    return (movers.length ? movers : [el]).map((part) =>
      part.animate(
        frames.map((transform) => ({ transform })),
        { composite: "add", easing: "ease-in-out", ...how },
      ),
    );
  };
  /** The same for everything: it sinks under the finger, and springs back. */
  const sink = (el) => {
    if (still.matches)
      return {
        by: 0,
        moves: [
          el.animate(
            { opacity: [0.7, 0.7] },
            { duration: 1, fill: "forwards" },
          ),
        ],
      };
    const { width, height } = el.getBoundingClientRect();
    // The same few pixels for a small thing as for one that fills the screen.
    const by = Math.min(0.12, 18 / Math.max(width, height, 1));
    const moves = move(el, ["scale(1)", `scale(${1 - by})`], {
      duration: 70,
      fill: "forwards",
    });
    return { by, moves };
  };
  const spring = ({ el, down }) => {
    for (const m of down.moves) m.cancel();
    if (still.matches || !el.isConnected) return;
    const sizes = [1 - down.by, 1 + down.by * 0.7, 1 - down.by * 0.3, 1];
    move(
      el,
      sizes.map((s) => `scale(${s})`),
      { duration: 380 },
    );
  };
  /** Things that are only there for fun do something of their own: `data-poke`.
   *  Empty, it is a thing that is heard again, and moves by itself if at all. */
  const TRICKS = {
    hop: [
      "none",
      "scale(1.1, 0.86)",
      "translateY(-22%) scale(0.95, 1.08)",
      "scale(1.06, 0.92)",
      "none",
    ],
    spin: ["none", "rotate(200deg) scale(1.15)", "rotate(360deg)"],
    puff: ["none", "scale(1.25, 0.8)", "scale(0.9, 1.15)", "none"],
  };
  const poke = (el) => {
    const trick = TRICKS[el.dataset.poke];
    if (trick && !still.matches) move(el, trick, { duration: 620 });
  };
  /** A ring where the finger landed. It outlives a change of screen. */
  const ring = (x, y, soft) => {
    if (still.matches) return;
    const el = document.createElement("div");
    el.className = soft ? "ring soft" : "ring";
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    document.body.append(el);
    el.animate(
      { transform: ["scale(0.3)", "scale(1)"], opacity: [1, 1, 0] },
      { duration: 420, easing: "ease-out", fill: "forwards" },
    ).onfinish = () => el.remove();
  };

  const click = (el) =>
    el.dispatchEvent(
      new MouseEvent("click", { bubbles: true, cancelable: true }),
    );

  document.addEventListener("pointerdown", (e) => {
    latest = performance.now();
    if (e.isPrimary) ours = false;
    if (e.button || !e.target.closest?.(".child, .adult")) return;
    const child = e.target.closest(".child");
    if (child && holding() && !e.target.closest("#draw, #paint")) {
      ours = true;
      ring(e.clientX, e.clientY, true);
      return hold(MORE);
    }
    const el = under(e.target, e.clientX, e.clientY);
    if (!live(el)) return;
    ours = true;
    const now = el.dataset.now !== undefined;
    held.set(e.pointerId, { el, down: sink(el), since: latest, done: now });
    if (child) ring(e.clientX, e.clientY);
    if (now) click(el);
  });
  const lift = (e) => {
    const press = held.get(e.pointerId);
    held.delete(e.pointerId);
    if (!press) return;
    spring(press);
    if (press.done) return;
    // The way out and Wiz are where hands rest. An answer pressed slowly still counts.
    const rested = performance.now() - press.since > REST;
    if (!rested || press.el.dataset.rest !== "no") return press.el;
  };
  document.addEventListener("pointercancel", lift);
  document.addEventListener("pointerup", (e) => {
    const el = lift(e);
    if (!el?.isConnected || !live(el)) return;
    const box = el.getBoundingClientRect();
    const [x, y] = [e.clientX, e.clientY];
    if (
      x < box.left - SLIP ||
      x > box.right + SLIP ||
      y < box.top - SLIP ||
      y > box.bottom + SLIP
    )
      return;
    // One press at a time: other fingers still down do not count as well.
    for (const other of held.values()) spring(other);
    held.clear();
    // What is only for fun changes nothing, so it can be pressed as fast as they like.
    if (el.dataset.poke === undefined && el.closest(".child")) hold(AGAIN);
    poke(el);
    click(el);
  });
  // A key that is held down repeats, and is no more meant than a double tap.
  document.addEventListener(
    "keydown",
    (e) => {
      if (!["Enter", " "].includes(e.key) || !e.target.closest?.(".child"))
        return;
      latest = performance.now();
      if (!e.repeat && !holding()) return;
      e.preventDefault();
      e.stopImmediatePropagation();
    },
    { capture: true },
  );
  // The browser's own click for the same press comes later, and could land on
  // whatever has appeared there since. Those from a keyboard have no `detail`.
  document.addEventListener(
    "click",
    (e) => {
      if (!ours || !e.isTrusted || !e.detail) return;
      e.preventDefault();
      e.stopImmediatePropagation();
    },
    { capture: true },
  );
};
