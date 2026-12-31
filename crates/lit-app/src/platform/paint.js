// Paper to paint on, with a crayon for each finger. What is painted is kept here while the
// app is open, and nowhere else.
const painting = () => {
  /** Wider than any fingertip, in pixels: a hand resting on the paper. */
  const PALM = 70;
  let [paper, ink, colour] = [null, null, null];
  /** The last picture, for coming back to. */
  let kept = null;
  const fingers = new Map();

  /** Wax only sticks to the bumps in the paper. */
  const waxes = new Map();
  const wax = (hex) => {
    if (waxes.has(hex)) return waxes.get(hex);
    const tile = Object.assign(document.createElement("canvas"), {
      width: 128,
      height: 128,
    });
    const t = tile.getContext("2d");
    t.fillStyle = hex;
    t.fillRect(0, 0, 128, 128);
    const dots = t.getImageData(0, 0, 128, 128);
    for (let i = 3; i < dots.data.length; i += 4)
      dots.data[i] = Math.random() < 0.2 ? 60 : 215 + Math.random() * 40;
    t.putImageData(dots, 0, 0);
    waxes.set(hex, ink.createPattern(tile, "repeat"));
    return waxes.get(hex);
  };

  const line = (from, to) => {
    const wide = Math.max(14, Math.min(paper.width, paper.height) * 0.032);
    ink.globalCompositeOperation = colour ? "source-over" : "destination-out";
    ink.strokeStyle = colour ? wax(colour) : "#000";
    ink.lineWidth = colour ? wide : wide * 3;
    ink.lineCap = "round";
    ink.beginPath();
    ink.moveTo(...from);
    ink.lineTo(...to);
    ink.stroke();
  };

  const fit = () => {
    if (!paper?.isConnected) return;
    const { width, height } = paper.getBoundingClientRect();
    const sharp = Math.min(devicePixelRatio || 1, 2);
    const [w, h] = [Math.round(width * sharp), Math.round(height * sharp)];
    if (!w || !h || (paper.width === w && paper.height === h)) return;
    const old = kept;
    paper.width = w;
    paper.height = h;
    // Whole again when the screen has turned, however it was held.
    if (old?.width) {
      const by = Math.min(w / old.width, h / old.height);
      const [ow, oh] = [old.width * by, old.height * by];
      ink.drawImage(old, (w - ow) / 2, (h - oh) / 2, ow, oh);
    }
    keep();
  };
  const keep = () => {
    kept ??= document.createElement("canvas");
    kept.width = paper.width;
    kept.height = paper.height;
    if (kept.width) kept.getContext("2d").drawImage(paper, 0, 0);
  };

  const at = (e) => {
    const box = paper.getBoundingClientRect();
    return [
      ((e.clientX - box.left) * paper.width) / box.width,
      ((e.clientY - box.top) * paper.height) / box.height,
    ];
  };
  const lift = (e) => {
    if (fingers.delete(e.pointerId) && !fingers.size) keep();
  };

  window.litPaint = {
    begin() {
      paper = document.getElementById("paint");
      ink = paper.getContext("2d");
      waxes.clear();
      fingers.clear();
      fit();
      new ResizeObserver(fit).observe(paper);
      paper.addEventListener("pointerdown", (e) => {
        if (e.button || e.width > PALM) return;
        const p = at(e);
        fingers.set(e.pointerId, p);
        line(p, p);
      });
      paper.addEventListener("pointermove", (e) => {
        if (!fingers.has(e.pointerId)) return;
        // Everywhere the finger has been, not only where it is now.
        const been = e.getCoalescedEvents?.() ?? [];
        for (const step of been.length ? been : [e]) {
          const p = at(step);
          line(fingers.get(e.pointerId), p);
          fingers.set(e.pointerId, p);
        }
      });
      for (const end of ["pointerup", "pointercancel", "pointerleave"])
        paper.addEventListener(end, lift);
    },
    with(hex) {
      colour = hex;
    },
    fresh() {
      ink.clearRect(0, 0, paper.width, paper.height);
      keep();
    },
  };
};
