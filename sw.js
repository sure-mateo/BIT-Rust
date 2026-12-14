// Service Worker for 'بت Live' PWA
const CACHE_NAME = 'bitlive-v2-alpha';
const STATIC_ASSETS = [
  './',
  './index.php',
  './manifest.json',
  './assets/images/logo.png',
  './assets/css/app-glass.css',
  './assets/js/app-core.js'
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => {
      return cache.addAll(STATIC_ASSETS).catch((err) => {
        console.warn('Cache addAll warning:', err);
      });
    })
  );
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) => {
      return Promise.all(
        keys.map((key) => {
          if (key !== CACHE_NAME) {
            return caches.delete(key);
          }
        })
      );
    })
  );
  self.clients.claim();
});

self.addEventListener('fetch', (event) => {
  // Only handle GET requests and skip API / dynamic PHP data streams
  if (event.request.method !== 'GET') return;
  const url = new URL(event.request.url);

  if (url.pathname.endsWith('api.php') || 
      url.pathname.endsWith('player.php') || 
      url.pathname.endsWith('ajax-user.php') || 
      url.pathname.endsWith('.m3u8') || 
      url.pathname.endsWith('.ts')) {
    return; // Pass through to network
  }

  event.respondWith(
    caches.match(event.request).then((cachedResponse) => {
      if (cachedResponse) return cachedResponse;
      return fetch(event.request).then((networkResponse) => {
        return networkResponse;
      }).catch(() => {
        return cachedResponse;
      });
    })
  );
});
