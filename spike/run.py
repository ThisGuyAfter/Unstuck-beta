import base64, functools, http.server, io, json, threading, urllib.parse, urllib.request
from PIL import Image
from playwright.sync_api import sync_playwright

def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "unstuck-test/1.0 (github actions)"})
    return urllib.request.urlopen(req, timeout=60).read()

def messy():
    q = urllib.parse.urlencode({"action": "query", "format": "json", "generator": "search", "gsrsearch": "messy room",
                                "gsrnamespace": 6, "gsrlimit": 25, "prop": "imageinfo", "iiprop": "url", "iiurlwidth": 1024})
    for attempt in range(8):
        reply = json.loads(get("https://commons.wikimedia.org/w/api.php?" + q))
        if "query" in reply: break
        __import__("time").sleep(20)
    if "query" not in reply: raise SystemExit("commons said: " + json.dumps(reply)[:600])
    pages = reply["query"]["pages"]
    out = []
    for p in sorted(pages.values(), key=lambda p: p["index"]):
        try:
            im = Image.open(io.BytesIO(get(p["imageinfo"][0]["thumburl"]))).convert("RGB")
        except Exception as e:
            print("skip", e); continue
        buf = io.BytesIO(); im.save(buf, "JPEG")
        out.append((p["title"], "data:image/jpeg;base64," + base64.b64encode(buf.getvalue()).decode()))
        if len(out) == 3: break
    return out

H = functools.partial(http.server.SimpleHTTPRequestHandler, directory="spike")
s = http.server.ThreadingHTTPServer(("127.0.0.1", 8768), H)
threading.Thread(target=s.serve_forever, daemon=True).start()
photos = messy()
questions = ["What objects are on the floor? Answer with a short list.",
             "What objects are on the tables and desks? Answer with a short list.",
             "What objects are on the sofa, chairs or bed? Answer with a short list.",
             "List the small loose items you can see."]
with sync_playwright() as p:
    page = p.chromium.launch().new_page()
    page.goto("http://127.0.0.1:8768/")
    for kind in ["HuggingFaceTB/SmolVLM-500M-Instruct"]:
        lines = []
        for title, url in photos:
            r = page.evaluate("""([image, kind, questions]) => new Promise(ok => {
                const w = new Worker('./worker.js', { type: 'module' });
                w.onmessage = ({ data }) => { w.terminate(); ok(data); };
                setTimeout(() => ok({ error: 'timeout' }), 600000);
                w.postMessage({ image, kind, questions });
            })""", [url, kind, questions])
            mb = round(sum(r.get("sizes", {}).values()) / 1e6)
            lines.append(f"{title} {mb}MB {r.get('seconds')}s: {r.get('error') or ' || '.join(r['out'])}"[:900])
        print(f"::warning title={kind.split('/')[-1]}::" + "%0A".join(x.replace("%", "%25").replace("\n", " ") for x in lines), flush=True)
