import base64, functools, http.server, json, threading
from playwright.sync_api import sync_playwright
H = functools.partial(http.server.SimpleHTTPRequestHandler, directory="spike")
s = http.server.ThreadingHTTPServer(("127.0.0.1", 8768), H)
threading.Thread(target=s.serve_forever, daemon=True).start()
variants = {
    "q4-mix": {"embed_tokens": "fp16", "vision_encoder": "fp16", "encoder_model": "q4", "decoder_model_merged": "q4"},
    "q8": "q8",
}
with sync_playwright() as p:
    page = p.chromium.launch().new_page()
    page.goto("http://127.0.0.1:8768/")
    for name, dtype in variants.items():
        lines = []
        for n in ["000000000632", "000000000802"]:
            url = "data:image/jpeg;base64," + base64.b64encode(open(f"/tmp/{n}.jpg", "rb").read()).decode()
            r = page.evaluate("""([image, dtype]) => new Promise(ok => {
                const w = new Worker('./worker.js', { type: 'module' });
                w.onmessage = ({ data }) => { w.terminate(); ok(data); };
                setTimeout(() => ok({ error: 'timeout' }), 600000);
                w.postMessage({ image, dtype });
            })""", [url, dtype])
            mb = {k: round(v / 1e6) for k, v in r.get("sizes", {}).items()}
            lines.append(f"{n} MB={mb} total={sum(mb.values())}")
            if "error" in r:
                lines.append(r["error"][:300])
                continue
            o = r["out"]
            lines.append(f"OD {o['<OD>'][1]}: {o['<OD>'][0]['labels']}")
            lines.append(f"DENSE {o['<DENSE_REGION_CAPTION>'][1]}: {o['<DENSE_REGION_CAPTION>'][0]['labels']}")
            lines.append(f"CAPTION: {o['<MORE_DETAILED_CAPTION>'][0][:400]}")
        print(f"::warning title={name}::" + "%0A".join(x.replace("%", "%25").replace("\n", " ") for x in lines), flush=True)
