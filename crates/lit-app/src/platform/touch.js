// Keeps small hands from upsetting the page, and lets Wiz watch them.
const touch = () => {
  // Pinching is also turned off by `touch-action` in base.css. These catch browsers
  // that zoom regardless: Safari's own gesture, and a laptop's touchpad.
  const never = (e) => e.preventDefault();
  document.addEventListener("gesturestart", never, { passive: false });
  document.addEventListener("wheel", (e) => e.ctrlKey && never(e), {
    passive: false,
  });
  // A finger that rests on something should not open a menu or drag it away.
  for (const kind of ["contextmenu", "dragstart"])
    document.addEventListener(kind, (e) => {
      if (e.target.closest?.(".child")) never(e);
    });

  // Wiz looks where the child touches, then back.
  let back;
  const look = (x, y) => {
    for (const eyes of document.querySelectorAll(".wiz .look")) {
      const box = eyes.getBoundingClientRect();
      if (!box.width) continue;
      const [dx, dy] = [x - box.x - box.width / 2, y - box.y - box.height / 2];
      const far = Math.hypot(dx, dy) || 1;
      const by = Math.min(1, far / 80) * 11;
      eyes.style.transform = `translate(${(dx / far) * by}px, ${(dy / far) * by}px)`;
    }
  };
  document.addEventListener("pointerdown", (e) => {
    look(e.clientX, e.clientY);
    clearTimeout(back);
    back = setTimeout(() => {
      for (const eyes of document.querySelectorAll(".wiz .look"))
        eyes.style.transform = "";
    }, 1400);
  });
};
