// Caches only the static shell. Pages carry secrets and always come from the network.
const CACHE = "sequeto-v2";
const CASCA = ["/offline.html", "/app.css?v=2", "/app.js?v=2", "/icons/icon.svg"];

self.addEventListener("install", (e) => {
    e.waitUntil(caches.open(CACHE).then((c) => c.addAll(CASCA)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
    e.waitUntil(
        caches.keys()
            .then((nomes) => Promise.all(nomes.filter((n) => n !== CACHE).map((n) => caches.delete(n))))
            .then(() => self.clients.claim()),
    );
});

self.addEventListener("fetch", (e) => {
    const { request } = e;
    if (request.method !== "GET") return;
    if (request.mode === "navigate") {
        e.respondWith(fetch(request).catch(() => caches.match("/offline.html")));
        return;
    }
    e.respondWith(caches.match(request).then((achado) => achado || fetch(request)));
});
