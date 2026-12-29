// Service worker: keeps a copy of the app so it works with no connection.
//
// The page sends a list of everything it needs. After that the network is tried
// first, so updates arrive, and the copy is used when there is none.
const open = () => caches.open("lit");

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));

self.addEventListener("message", (e) => {
  e.waitUntil(
    open().then((cache) =>
      Promise.allSettled(
        e.data.map(async (url) => (await cache.match(url)) ?? cache.add(url)),
      ),
    ),
  );
});

self.addEventListener("fetch", (e) => {
  if (
    e.request.method !== "GET" ||
    !e.request.url.startsWith(self.location.origin)
  )
    return;
  e.respondWith(
    (async () => {
      const cache = await open();
      try {
        const fresh = await fetch(e.request);
        if (fresh.ok) {
          await cache.put(e.request, fresh.clone());
          return fresh;
        }
        // Just after an update, an old page may ask for files that are gone.
        return (await cache.match(e.request, { ignoreSearch: true })) ?? fresh;
      } catch (offline) {
        const copy = await cache.match(e.request, { ignoreSearch: true });
        if (copy) return copy;
        throw offline;
      }
    })(),
  );
});
