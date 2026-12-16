// Shared by the three design candidates: letter shapes, colours, pictures, sound.
// Plain script, so each page opens straight from disk.
const Lit = (() => {
  const NS = "http://www.w3.org/2000/svg";

  /** s("circle", {r: 4}, child, child) */
  function s(tag, attrs = {}, ...kids) {
    const el = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) {
      if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
      else if (v != null) el.setAttribute(k, v);
    }
    el.append(...kids.flat().filter(Boolean));
    return el;
  }

  // Copied from crates/lit-core/src/letter-strokes.txt.
  const STROKES = {
    a: ["M62 57 A30 30 0 1 0 62 83", "M65 40 L65 100"],
    b: ["M10 0 L10 100", "M13 57 A30 30 0 1 1 13 83"],
    c: ["M58 50 A30 30 0 1 0 58 90"],
    m: ["M10 40 L10 100", "M10 62 C14 36 46 34 46 62 L46 100", "M46 62 C50 36 82 34 82 62 L82 100"],
    n: ["M10 40 L10 100", "M10 66 C14 36 56 32 56 66 L56 100"],
    p: ["M10 40 L10 140", "M13 57 A30 30 0 1 1 13 83"],
    s: ["M50 50 C42 36 12 36 12 54 C12 72 52 66 52 84 C52 104 18 104 8 90"],
    t: ["M24 10 L24 84 C24 100 36 102 46 96", "M6 42 L44 42"],
    u: ["M10 40 L10 74 C10 106 54 106 56 74", "M56 40 L56 100"],
  };
  const EDGES = { a: [5, 65], b: [10, 70], c: [5, 58], m: [10, 82], n: [10, 56], p: [10, 70], s: [8, 52], t: [6, 46], u: [10, 56] };

  /**
   * A word centred on 0,0 by its small-letter height. `line` draws the outline,
   * `fill` the letter itself.
   */
  function word(text, { weight = 22, edge = 9, line, fill, gap = 30, cap = "round" }) {
    let x = 0;
    const paths = [];
    for (const ch of text) {
      const [lo, hi] = EDGES[ch];
      for (const d of STROKES[ch]) paths.push(s("path", { d, transform: `translate(${x - lo} 0)` }));
      x += hi - lo + gap;
    }
    const g = (stroke, width) =>
      s("g", { stroke, "stroke-width": width, fill: "none", "stroke-linecap": cap, "stroke-linejoin": "round" },
        paths.map((p) => p.cloneNode()));
    const tall = /[bdfhklt]/.test(text) ? 12 : 0;
    const tail = /[gjpqy]/.test(text) ? 20 : 0;
    return s("g", { transform: `translate(${-(x - gap) / 2} ${-70 + tall - tail})` },
      line && g(line, weight + edge * 2), g(fill, weight));
  }

  // --- Colour -------------------------------------------------------------
  const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const gam = (c) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);
  const rgb = (hex) => [1, 3, 5].map((i) => lin(parseInt(hex.slice(i, i + 2), 16) / 255));
  function toLch(hex) {
    const [r, g, b] = rgb(hex);
    const [l, m, n] = [
      0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b,
      0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b,
      0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b,
    ].map(Math.cbrt);
    const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * n;
    const q = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * n;
    return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * n, Math.hypot(a, q), (Math.atan2(q, a) * 180) / Math.PI];
  }
  /** Lowers the strength of a colour until a screen can show it. */
  function lch(L, C, H) {
    for (let c = C; ; c -= 0.005) {
      const a = Math.max(c, 0) * Math.cos((H * Math.PI) / 180);
      const b = Math.max(c, 0) * Math.sin((H * Math.PI) / 180);
      const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
      const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
      const n = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
      const out = [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * n,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * n,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * n,
      ];
      if (c <= 0 || out.every((v) => v > -0.001 && v < 1.001))
        return "#" + out.map((v) => Math.round(gam(Math.min(1, Math.max(0, v))) * 255).toString(16).padStart(2, "0")).join("");
    }
  }
  const lum = (hex) => rgb(hex).reduce((t, v, i) => t + v * [0.2126, 0.7152, 0.0722][i], 0);
  const contrast = (a, b) => {
    const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
    return (hi + 0.05) / (lo + 0.05);
  };

  // The companions a favourite colour can be paired with.
  const PRIMARIES = { red: "#f0262b", yellow: "#ffcf00", green: "#12a84b", blue: "#1463ff", pink: "#ff7ab8", orange: "#ff7a00" };
  const turn = (a, b) => Math.abs(((a - b + 540) % 360) - 180);

  /**
   * A palette from one favourite colour: the colour itself, a dark and a light
   * of it, ink, and the companions furthest from it and from each other.
   */
  function palette(fav) {
    const [L, C, H] = toLch(fav);
    const others = [];
    const pool = Object.values(PRIMARIES);
    const hue = (hex) => toLch(hex)[2];
    while (others.length < 3) {
      const far = (hex) => Math.min(...[fav, ...others].map((o) => turn(hue(hex), hue(o))));
      const best = pool.filter((p) => !others.includes(p)).sort((a, b) => far(b) - far(a))[0];
      others.push(best);
    }
    const ink = lch(0.2, 0.09, H);
    return {
      fav, others, ink,
      dark: lch(Math.min(L * 0.62, 0.42), C * 0.8, H),
      deep: lch(0.3, 0.11, H),
      light: lch(0.93, 0.09, H),
      on: (bg) => (contrast(bg, "#ffffff") > contrast(bg, ink) ? "#ffffff" : ink),
    };
  }
  const FAVOURITES = ["#f0262b", "#ff7a00", "#ffcf00", "#12a84b", "#1463ff", "#8a3ffc", "#ff7ab8"];

  // --- Pictures, about 200 units across, centred on 0,0 --------------------
  const PICTURES = {
    moon: (p, o) => [
      s("path", { d: "M28 -84 A86 86 0 1 0 84 34 A68 68 0 0 1 28 -84 Z", fill: "#ffd60a", ...o }),
      s("path", { d: "M-38 14 q10 12 22 2", fill: "none", ...o }),
      s("path", { d: "M-22 46 q18 14 38 4", fill: "none", ...o }),
    ],
    sun: (p, o) => [
      s("g", { fill: "#ff7a00", ...o }, Array.from({ length: 8 }, (_, i) =>
        s("path", { d: "M-17 -62 L0 -98 L17 -62 Z", transform: `rotate(${i * 45})` }))),
      s("circle", { r: 58, fill: "#ffd60a", ...o }),
      s("path", { d: "M-24 -10 v2 M24 -10 v2 M-22 16 q22 22 44 0", fill: "none", ...o }),
    ],
    cat: (p, o) => [
      s("path", { d: "M-70 -20 L-62 -86 L-24 -58 Q0 -64 24 -58 L62 -86 L70 -20 Q84 72 0 74 Q-84 72 -70 -20 Z", fill: "#ff7a00", ...o }),
      s("path", { d: "M-30 -6 v6 M30 -6 v6 M-9 20 h18 l-9 10 Z M0 30 q-12 18 -26 8 M0 30 q12 18 26 8 M-92 14 l30 6 M92 14 l-30 6", fill: "none", ...o }),
    ],
    cup: (p, o) => [
      s("path", { d: "M52 -32 h22 q24 0 24 26 q0 34 -40 34", fill: "none", ...o }),
      s("path", { d: "M-66 -58 H60 L48 56 Q46 74 28 74 H-34 Q-52 74 -54 56 Z", fill: "#1463ff", ...o }),
      s("path", { d: "M-61 -14 H55", fill: "none", ...o }),
    ],
  };
  function picture(name, { line, width = 9, size = 1 }) {
    const o = { stroke: line, "stroke-width": width, "stroke-linejoin": "round", "stroke-linecap": "round" };
    return s("g", { transform: `scale(${size})` }, PICTURES[name](null, o));
  }

  // --- Sound, borrowed from the proof of concept ----------------------------
  let turnNo = 0;
  let playing;
  async function say(...clips) {
    const mine = ++turnNo;
    playing?.pause();
    for (const c of clips) {
      if (mine !== turnNo) return;
      playing = new Audio(`../crates/lit-app/assets/voice/${c}.mp3`);
      await new Promise((next) => {
        playing.onended = playing.onerror = playing.onpause = next;
        playing.play().catch(next);
      });
    }
  }

  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const wait = (ms) => new Promise((r) => setTimeout(r, calm ? Math.min(ms, 250) : ms));
  /** Runs `step(0..1)` over time. Jumps to the end when motion is reduced. */
  const animate = (ms, step, ease = (t) => (t < 0.5 ? 2 * t * t : 1 - (2 - 2 * t) ** 2 / 2)) =>
    new Promise((done) => {
      if (calm) return step(1), done();
      const t0 = performance.now();
      requestAnimationFrame(function frame(now) {
        const t = Math.min(1, Math.max(0, (now - t0) / ms));
        step(ease(t));
        t < 1 ? requestAnimationFrame(frame) : done();
      });
    });
  /** Makes an SVG group work as a button for fingers, mice and keyboards. */
  function tappable(el, label, act) {
    el.setAttribute("role", "button");
    el.setAttribute("tabindex", "0");
    el.setAttribute("aria-label", label);
    el.classList.add("tap");
    el.addEventListener("click", act);
    el.addEventListener("keydown", (e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), act(e)));
    return el;
  }
  /** Calls `draw(width, height)` now and on resize, with the short side fixed. */
  function stage(svg, short, draw) {
    let last = "";
    const fit = () => {
      const r = innerWidth / innerHeight;
      const [w, h] = r > 1 ? [Math.round(short * r), short] : [short, Math.round(short / r)];
      if (last === `${w} ${h}`) return;
      last = `${w} ${h}`;
      svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
      draw(w, h);
    };
    addEventListener("resize", fit);
    fit();
    return () => ((last = ""), fit());
  }

  return { s, word, palette, FAVOURITES, picture, say, wait, animate, tappable, stage, calm };
})();
