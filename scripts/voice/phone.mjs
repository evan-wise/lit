// Runs things inside Lit on a plugged-in phone, or in a browser on this computer that
// was started with --remote-debugging-port, given as --port. Shared by pull.mjs and
// notes.mjs. Needs a test build, as scripts/android.sh makes, and adb.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const APP = "app.lit.reading";

/** Opens a way to the web view inside the app. Returns the port it is on. */
function reachPhone() {
  const sdk = join(
    process.env.ANDROID_HOME ?? join(homedir(), "Android/Sdk"),
    "platform-tools/adb",
  );
  const adb = (...args) =>
    execFileSync(existsSync(sdk) ? sdk : "adb", args, {
      encoding: "utf8",
    }).trim();
  let pid;
  try {
    pid = adb("shell", "pidof", APP);
  } catch {
    throw new Error(
      "Lit isn't running. Plug in one phone, allow USB debugging, and open Lit on it.",
    );
  }
  const port = adb(
    "forward",
    "tcp:0",
    `localabstract:webview_devtools_remote_${pid}`,
  );
  process.on("exit", () => adb("forward", "--remove", `tcp:${port}`));
  return port;
}

const port =
  process.argv.find((a) => a.startsWith("--port="))?.slice(7) ?? reachPhone();
const pages = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const page = pages.find((p) => p.type === "page");
if (!page) throw new Error("No open page was found.");
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((done, fail) => {
  socket.onopen = done;
  socket.onerror = () => fail(new Error("The page would not let us in."));
});

let count = 0;
/** Runs a function in the page, and returns what it makes. */
export function run(act, ...args) {
  const id = ++count;
  const expression = `(${act})(...${JSON.stringify(args)})`;
  return new Promise((done, fail) => {
    const hear = ({ data }) => {
      const reply = JSON.parse(data);
      if (reply.id !== id) return;
      socket.removeEventListener("message", hear);
      const wrong = reply.error ?? reply.result.exceptionDetails;
      wrong
        ? fail(new Error(JSON.stringify(wrong)))
        : done(reply.result.result.value);
    };
    socket.addEventListener("message", hear);
    const params = { expression, awaitPromise: true, returnByValue: true };
    socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params }));
  });
}

export const leave = () => socket.close();
