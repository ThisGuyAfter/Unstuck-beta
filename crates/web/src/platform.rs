//! The few browser features the app needs, as small JavaScript functions.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
function db() {
  return new Promise((ok, no) => {
    const r = indexedDB.open('unstuck', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('kv');
    r.onsuccess = () => ok(r.result);
    r.onerror = () => no(r.error);
  });
}
async function run(mode, op) {
  const d = await db();
  return new Promise((ok, no) => {
    const t = d.transaction('kv', mode);
    const q = op(t.objectStore('kv'));
    t.oncomplete = () => { d.close(); ok(q.result ?? null); };
    t.onerror = t.onabort = () => { d.close(); no(t.error); };
  });
}
export function idbGet(key) { return run('readonly', s => s.get(key)); }
export async function idbSet(key, value) { await run('readwrite', s => s.put(value, key)); }
export function legacyState() {
  try { return localStorage.getItem('unstuck.beta3.state'); } catch { return null; }
}
export function localDay() {
  const d = new Date();
  return Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400000);
}
export function nowMs() { return Date.now(); }
export function download(name, text, type) {
  const url = URL.createObjectURL(new Blob([text], { type }));
  const a = document.createElement('a');
  a.href = url; a.download = name; document.body.appendChild(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
export async function readText(ev) {
  const f = ev.target.files && ev.target.files[0];
  if (!f) return null;
  const text = await f.text();
  ev.target.value = '';
  return text;
}
export async function readImage(ev) {
  const f = ev.target.files && ev.target.files[0];
  if (!f) return null;
  const url = URL.createObjectURL(f);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const k = Math.min(1, 1024 / Math.max(img.width, img.height));
    const c = document.createElement('canvas');
    c.width = Math.round(img.width * k); c.height = Math.round(img.height * k);
    c.getContext('2d').drawImage(img, 0, 0, c.width, c.height);
    return c.toDataURL('image/jpeg', 0.8);
  } finally { URL.revokeObjectURL(url); ev.target.value = ''; }
}
export function analyzePhoto(image, labels, onProgress) {
  return new Promise((ok, no) => {
    const w = new Worker('./ai-worker.js', { type: 'module' });
    const end = (f, v) => { w.terminate(); f(v); };
    w.onmessage = ({ data }) => {
      if (data.progress) onProgress(data.progress);
      else if (data.error) end(no, data.error);
      else end(ok, data.result);
    };
    w.onerror = () => end(no, 'The vision model could not start.');
    w.postMessage({ image, labels: labels ? labels.split('|') : null });
  });
}
export function setFlag(on) {
  try { on ? localStorage.setItem('unstuck.deep', '1') : localStorage.removeItem('unstuck.deep'); } catch {}
}
export function flagged() {
  try { return localStorage.getItem('unstuck.deep') === '1'; } catch { return false; }
}
export function ask(message) { return window.confirm(message); }
export function toTop() { window.scrollTo(0, 0); }
export function registerWorker() {
  if ('serviceWorker' in navigator && !location.hostname.endsWith('tauri.localhost') && location.protocol.startsWith('http'))
    navigator.serviceWorker.register('./sw.js').catch(() => {});
}
"#)]
extern "C" {
    #[wasm_bindgen(catch, js_name = idbGet)]
    pub async fn idb_get(key: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = idbSet)]
    pub async fn idb_set(key: &str, value: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = legacyState)]
    pub fn legacy_state() -> Option<String>;
    #[wasm_bindgen(js_name = localDay)]
    pub fn local_day() -> f64;
    #[wasm_bindgen(js_name = nowMs)]
    pub fn now_ms() -> f64;
    pub fn download(name: &str, text: &str, mime: &str);
    #[wasm_bindgen(catch, js_name = readText)]
    pub async fn read_text(ev: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = readImage)]
    pub async fn read_image(ev: JsValue) -> Result<JsValue, JsValue>;
    pub fn ask(message: &str) -> bool;
    #[wasm_bindgen(js_name = setFlag)]
    pub fn set_flag(on: bool);
    pub fn flagged() -> bool;
    #[wasm_bindgen(catch, js_name = analyzePhoto)]
    pub async fn analyze_photo(
        image: &str,
        labels: &str,
        on_progress: &Closure<dyn FnMut(String)>,
    ) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = toTop)]
    pub fn to_top();
    #[wasm_bindgen(js_name = registerWorker)]
    pub fn register_worker();
}
