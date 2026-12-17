// Cuts a speech model's graph down to a few words.
//
// Kaldi ships the graph as two OpenFst files: HCLr turns sounds into words, for
// the whole dictionary, and Gr says which words follow which. We follow only the
// paths in HCLr that spell the words we want, and let any follow any, so Gr is
// needed only for its list of words.

const FST = 2125659606;
const SYMBOLS = 2125658996;

function reader(file, at) {
  const text = () => {
    const n = file.readInt32LE(at);
    at += 4 + n;
    return file.toString("utf8", at - n, at);
  };
  const long = () => Number(file.readBigInt64LE((at += 8) - 8));
  const int = () => file.readInt32LE((at += 4) - 4);
  return { text, long, int, at: () => at };
}

/** The model's words and their numbers. */
export function symbols(file) {
  const magic = Buffer.alloc(4);
  magic.writeInt32LE(SYMBOLS);
  const r = reader(file, file.indexOf(magic) + 4);
  r.text();
  r.long();
  const list = new Map();
  for (let n = r.long(); n > 0; n--) list.set(r.text(), r.long());
  return list;
}

/** A graph that hears any of `words`, any number of times. */
export function smallGraph(file, words, silent) {
  const magic = Buffer.alloc(4);
  magic.writeInt32LE(FST);
  // A plain graph sits inside a wrapper for looking ahead.
  const r = reader(file, file.indexOf(magic, 4) + 4);
  if (r.text() !== "const" || r.text() !== "standard") throw new Error("unexpected graph");
  const [version, flags] = [r.int(), r.int()];
  if (version !== 2 || flags !== 0) throw new Error("unexpected graph layout");
  r.long();
  const [start, stateCount, arcCount] = [r.long(), r.long(), r.long()];
  const STATE = 20;
  const ARC = 16;
  const statesAt = r.at();
  const arcsAt = statesAt + stateCount * STATE;
  if (arcsAt + arcCount * ARC > file.length) throw new Error("the graph is cut short");

  const wanted = new Set([0, ...words]);
  const quiet = new Set(silent);
  const cost = Math.log(words.length);
  const states = new Map();
  const queue = [start];
  for (const s of queue) {
    if (states.has(s)) continue;
    const at = statesAt + s * STATE;
    const first = file.readUInt32LE(at + 4);
    const arcs = [];
    for (let i = first; i < first + file.readUInt32LE(at + 8); i++) {
      const a = arcsAt + i * ARC;
      const [sound, word] = [file.readInt32LE(a), file.readInt32LE(a + 4)];
      if (!wanted.has(word)) continue;
      const next = file.readInt32LE(a + 12);
      const weight = file.readFloatLE(a + 8) + (word ? cost : 0);
      arcs.push({ sound: quiet.has(sound) ? 0 : sound, word, weight, next });
      queue.push(next);
    }
    states.set(s, { end: file.readFloatLE(at), arcs });
  }

  // Most paths lead to words that were left out. Keep those that reach an end.
  const before = new Map();
  for (const [s, { arcs }] of states) {
    for (const { next } of arcs) before.set(next, [...(before.get(next) ?? []), s]);
  }
  const useful = new Set();
  const ends = [...states].filter(([, s]) => Number.isFinite(s.end)).map(([s]) => s);
  for (const s of ends) {
    if (useful.has(s)) continue;
    useful.add(s);
    ends.push(...(before.get(s) ?? []));
  }
  if (!useful.has(start)) throw new Error("no words are left in the graph");
  const kept = [...states.keys()].filter((s) => useful.has(s));
  return write(kept, states, new Map(kept.map((s, i) => [s, i])));
}

function write(kept, states, number) {
  const parts = [];
  const put = (size, how, value) => {
    const b = Buffer.alloc(size);
    b[`write${how}LE`](value);
    parts.push(b);
  };
  const int = (v) => put(4, "Int32", v);
  const long = (v) => put(8, "BigInt64", BigInt(v));
  const float = (v) => put(4, "Float", v);
  const text = (v) => {
    int(v.length);
    parts.push(Buffer.from(v));
  };
  int(FST);
  text("vector");
  text("standard");
  int(2); // version
  int(0); // flags
  long(3); // properties: can be counted, can be changed
  long(0); // start
  long(kept.length);
  long(0); // arcs, counted as they are read
  for (const s of kept) {
    const { end, arcs } = states.get(s);
    const live = arcs.filter((a) => number.has(a.next));
    float(end);
    long(live.length);
    for (const a of live) {
      int(a.sound);
      int(a.word);
      float(a.weight);
      int(number.get(a.next));
    }
  }
  return Buffer.concat(parts);
}
