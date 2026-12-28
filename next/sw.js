// CACHE and FILES are filled in by the build. Network first, cache when offline.
const CACHE = 'unstuck-rs-d9519c2b';
const FILES = ['./','./.trunk-lock','./icon.svg','./index.html','./manifest.webmanifest','./snippets/unstuck-web-9c2bb9eac0218b06/inline0.js','./style-6b5454c578a56da6.css','./unstuck-web-0aac00871edd4af2.js','./unstuck-web-c9934ba99015f502_bg.wasm'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys()
  .then(keys => Promise.all(keys.filter(k => k.startsWith('unstuck-rs-') && k !== CACHE).map(k => caches.delete(k))))
  .then(() => self.clients.claim())));
self.addEventListener('fetch', e => {
  const url = new URL(e.request.url);
  if (e.request.method !== 'GET' || url.origin !== location.origin) return;
  e.respondWith(fetch(e.request, { cache: 'no-cache' })
    .then(res => { if (res.ok) { const copy = res.clone(); caches.open(CACHE).then(c => c.put(e.request, copy)); } return res; })
    .catch(() => caches.match(e.request, { ignoreVary: true }).then(c => c || caches.match('./index.html'))));
});
