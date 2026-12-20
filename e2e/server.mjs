// Serves the built web app. Started by playwright.config.mjs, and by the offline
// test, which needs a server of its own to switch off.
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(
  new URL("../target/dx/lit-app/release/web/public", import.meta.url),
);
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".mp3": "audio/mpeg",
  ".svg": "image/svg+xml",
  ".css": "text/css",
};

/** Port 0 picks a free one. */
export async function serve(port = 0) {
  const server = createServer((req, res) => {
    const path = join(
      ROOT,
      new URL(req.url, "http://x").pathname.replace(/\/$/, "/index.html"),
    );
    if (!path.startsWith(ROOT) || !existsSync(path) || !statSync(path).isFile())
      return res.writeHead(404).end();
    res.writeHead(200, {
      "content-type": TYPES[extname(path)] ?? "application/octet-stream",
    });
    createReadStream(path).pipe(res);
  });
  await new Promise((done) => server.listen(port, done));
  return {
    port: server.address().port,
    url: `http://localhost:${server.address().port}`,
    stop() {
      const stopped = new Promise((done) => server.close(done));
      server.closeAllConnections();
      return stopped;
    },
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (!existsSync(join(ROOT, "index.html"))) {
    console.error(
      "Build the app first: cd crates/lit-app && dx build --platform web --release",
    );
    process.exit(1);
  }
  await serve(Number(process.env.PORT));
}
