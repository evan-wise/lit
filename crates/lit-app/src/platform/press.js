// Presses on the child's screens. A browser's own click is lost if the finger
// slides a little, rests too long, or is not the only one on the glass, and small
// children do all three. Here a finger that lands on something counts when it
// lifts, unless it has gone well away. Grown-ups' pages scroll, and keep clicks.
const presses = () => {
  const THINGS = "button, .tap";
  /** How far a finger may miss by, and how far it may slide off, in pixels. */
  const [NEAR, SLIP] = [24, 48];
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const held = new Map();
  let ours = false;

  const live = (el) => el?.closest(".child") && !el.disabled;
  const under = (target, x, y) => {
    const own = target.closest(THINGS);
    if (own || target.closest("#draw")) return own;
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
  const move = (el, frames, how) =>
    el.animate(
      frames.map((transform) => ({ transform })),
      { composite: "add", easing: "ease-in-out", ...how },
    );
  /** The same for everything: it sinks under the finger, and springs back. */
  const sink = (el) => {
    if (still.matches)
      return el.animate(
        { opacity: [0.7, 0.7] },
        { duration: 1, fill: "forwards" },
      );
    const { width, height } = el.getBoundingClientRect();
    // The same few pixels for a small thing as for one that fills the screen.
    const by = Math.min(0.12, 18 / Math.max(width, height, 1));
    const down = move(el, ["scale(1)", `scale(${1 - by})`], {
      duration: 70,
      fill: "forwards",
    });
    down.by = by;
    return down;
  };
  const spring = ({ el, down }) => {
    down.cancel();
    if (still.matches || !el.isConnected) return;
    const sizes = [1 - down.by, 1 + down.by * 0.7, 1 - down.by * 0.3, 1];
    move(
      el,
      sizes.map((s) => `scale(${s})`),
      { duration: 380 },
    );
  };
  /** A ring where the finger landed. It outlives a change of screen. */
  const ring = (x, y) => {
    if (still.matches) return;
    const el = document.createElement("div");
    el.className = "ring";
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    document.body.append(el);
    el.animate(
      { transform: ["scale(0.3)", "scale(1)"], opacity: [1, 1, 0] },
      { duration: 420, easing: "ease-out", fill: "forwards" },
    ).onfinish = () => el.remove();
  };

  document.addEventListener("pointerdown", (e) => {
    rest();
    if (e.isPrimary) ours = false;
    if (e.button || !e.target.closest?.(".child")) return;
    const el = under(e.target, e.clientX, e.clientY);
    if (!live(el)) return;
    ours = true;
    held.set(e.pointerId, { el, down: sink(el) });
    ring(e.clientX, e.clientY);
  });
  const lift = (e) => {
    const press = held.get(e.pointerId);
    held.delete(e.pointerId);
    if (press) spring(press);
    return press?.el;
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
    el.dispatchEvent(
      new MouseEvent("click", { bubbles: true, cancelable: true }),
    );
  });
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

  // Every few seconds, never on a beat, something that can be pressed wiggles.
  // Not ways out, words being read, or what a grown-up judges.
  const QUIET =
    '.grown-ups, [aria-label="Home"], [aria-label="Page back"], .text button, [aria-label="Rub out"], [aria-label="Not yet"], [aria-label="Yes"]';
  /** What moves: what is drawn on it, as blocks have no room to turn. */
  const PARTS =
    ".disc, .frame, .peeper, .arrow, .lights, .wiz .face, .icon, .letters, .picture";
  const shown = (el) => el.getClientRects().length > 0;
  const any = (list) => list[Math.floor(Math.random() * list.length)];
  let last;
  let timer;
  const rest = () => {
    clearTimeout(timer);
    timer = setTimeout(wiggle, 3500 + Math.random() * 3000);
  };
  const wiggle = () => {
    rest();
    const screen = document.querySelector(".child");
    if (!screen || screen.closest(".calm") || still.matches || held.size)
      return;
    const kinds = new Map();
    for (const el of screen.querySelectorAll(THINGS)) {
      if (el.disabled || el.matches(QUIET) || !shown(el)) continue;
      const kind = el.dataset.choice
        ? "answers"
        : el.closest(".paints, .shelf") ||
          (el.matches(".waiting")
            ? "waiting"
            : el.matches('[aria-label^="Letter "]')
              ? "windows"
              : el);
      kinds.set(kind, [...(kinds.get(kind) ?? []), el]);
    }
    // The way in comes up every other time.
    const way = [...kinds.keys()].find((k) => k.ariaLabel === "Play");
    const others = [...kinds.keys()].filter((k) => k !== last && k !== way);
    const kind = way && last !== way ? way : (any(others) ?? last);
    last = kind;
    const all = kinds.get(kind) ?? [];
    // Answers go together, left to right: one alone would look like a hint.
    const now = kind === "answers" ? all : all.length ? [any(all)] : [];
    now.forEach((el, i) => {
      const part = [...el.querySelectorAll(PARTS)].find(shown) ?? el;
      move(
        part,
        [0, -6, 5, -4, 2, 0].map((d) => `rotate(${d}deg)`),
        { duration: 650, delay: i * 110 + Math.random() * 60 },
      );
    });
  };
  rest();
};
