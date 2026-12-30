// Lists what was noted about the built-in voice in Lit on a plugged-in phone.
//
//   cd scripts/voice && npm run notes
//
// The notes are made in the app, under "Wiz's voice" on the grown-ups' page, in a
// build with --developer. Open Lit first. Nothing on the phone changes.
import { leave, run } from "./phone.mjs";

const saved = await run(() => localStorage.getItem("lit-voice-notes"));
const notes = Object.entries(JSON.parse(saved ?? "{}"));
const wrong = notes.filter(([, n]) => n.faults.length || n.words.trim());
for (const [name, { faults, words }] of wrong)
  console.log(
    `${name}: ${[...faults, words.trim()].filter(Boolean).join(", ")}`,
  );
console.log(`${notes.length} checked, ${wrong.length} with problems.`);
leave();
