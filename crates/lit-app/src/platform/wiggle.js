// Every few seconds, never on a beat, something that can be pressed on a child's
// screen wiggles. `data-wiggle` says how a thing takes part:
//   "no"     never: ways out, words being read, and what a grown-up judges
//   "first"  the way in, which comes up every other time
//   "answers" all together, as one alone would look like a hint
//   any other name: one of those with that name, so that many do not crowd out few
// Without it, a thing takes its turn like any other.
const wiggles = () => {
  /** What moves: what is drawn on it, as blocks have no room to turn. */
  const PARTS =
    ".disc, .frame, .critter, .peeper, .arrow, .lights, .wiz .face, .icon, .letters, .picture";
  const still = matchMedia("(prefers-reduced-motion: reduce)");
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
    if (!screen || screen.closest(".calm") || still.matches) return;
    const kinds = new Map();
    for (const el of screen.querySelectorAll("button, .tap")) {
      if (el.disabled || el.dataset.wiggle === "no" || !shown(el)) continue;
      const kind = el.dataset.wiggle ?? el;
      kinds.set(kind, [...(kinds.get(kind) ?? []), el]);
    }
    const others = [...kinds.keys()].filter((k) => k !== last && k !== "first");
    const kind =
      kinds.has("first") && last !== "first" ? "first" : (any(others) ?? last);
    last = kind;
    const all = kinds.get(kind) ?? [];
    // Answers go left to right.
    const now = kind === "answers" || all.length < 2 ? all : [any(all)];
    now.forEach((el, i) => {
      const part = [...el.querySelectorAll(PARTS)].find(shown) ?? el;
      part.animate(
        [0, -6, 5, -4, 2, 0].map((d) => ({ transform: `rotate(${d}deg)` })),
        {
          composite: "add",
          easing: "ease-in-out",
          duration: 650,
          delay: i * 110 + Math.random() * 60,
        },
      );
    });
  };

  // Not straight after a press.
  document.addEventListener("pointerdown", rest);
  rest();
};
