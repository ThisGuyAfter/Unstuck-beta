// CACHE and FILES are filled in by the build. Network first, cache when offline.
const CACHE = 'unstuck-rs-d9fcef26';
const FILES = ['./','./.trunk-lock','./ai-worker.js','./icon.svg','./index.html','./manifest.webmanifest','./snippets/unstuck-web-9c2bb9eac0218b06/inline0.js','./style-560c0f5571ac40c6.css','./unstuck-web-936cd8c30fe97aba_bg.wasm','./unstuck-web-bb79f23dc8b49c27.js'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys()
  .then(keys => Promise.all(keys.filter(k => k.startsWith('unstuck-rs-') && k !== CACHE).map(k => caches.delete(k))))
  .then(() => self.clients.claim())));
self.addEventListener('fetch', e => {
  const url = new URL(e.request.url);
  // The vision library has versioned addresses, so a saved copy is safe to reuse.
  if (e.request.method === 'GET' && url.origin === 'https://cdn.jsdelivr.net') {
    e.respondWith(caches.open('unstuck-vision-lib').then(async c => (await c.match(e.request)) ||
      fetch(e.request).then(res => { if (res.ok) c.put(e.request, res.clone()); return res; })));
    return;
  }
  if (e.request.method !== 'GET' || url.origin !== location.origin) return;
  e.respondWith(fetch(e.request, { cache: 'no-cache' })
    .then(res => { if (res.ok) { const copy = res.clone(); caches.open(CACHE).then(c => c.put(e.request, copy)); } return res; })
    .catch(() => caches.match(e.request, { ignoreVary: true }).then(c => c || caches.match('./index.html'))));
});
