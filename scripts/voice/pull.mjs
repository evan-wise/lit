// Makes the recordings on a plugged-in Android phone the app's built-in voice.
//
//   cd scripts/voice && npm install && npm run pull
//
// Open Lit on the phone first. Needs a test build, as scripts/android.sh makes,
// and adb. Takes every clip recorded in the app and writes it over the built-in
// one; nothing on the phone changes. To take them from a browser on this computer
// instead, start it with --remote-debugging-port=9222 and add `-- --port=9222`.
import { clips, readWav, save, saveMaster } from "./clips.mjs";
import { leave, run } from "./phone.mjs";

const names = await run(() => window.litVoice?.recorded() ?? []);
const known = new Set(clips.map((c) => c.name));
for (const name of names.filter((n) => known.has(n))) {
  const wav = Buffer.from(
    await run((n) => window.litVoice.copy(n), name),
    "base64",
  );
  const { audio, sampling_rate } = readWav(wav);
  saveMaster(name, wav);
  console.log(name, save(name, audio, sampling_rate), "seconds");
}
console.log(`${names.length} of ${clips.length} clips were recorded.`);
leave();
