"""Runs the built app in Chromium and analyses real photos with the real model."""
import functools, http.server, sys, threading
from playwright.sync_api import sync_playwright

dist, photos = sys.argv[1], sys.argv[2:]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=dist)
handler.func.log_message = lambda *a: None
handler.func.extensions_map[".wasm"] = "application/wasm"
server = http.server.ThreadingHTTPServer(("127.0.0.1", 8767), handler)
threading.Thread(target=server.serve_forever, daemon=True).start()

lines, failed = [], False
with sync_playwright() as p:
    page = p.chromium.launch().new_page()
    page.on("pageerror", lambda e: lines.append(f"page error: {e}"))
    page.goto("http://127.0.0.1:8767/")
    page.locator("nav button", has_text="Room").click()
    for photo in photos:
        page.set_input_files("#before", photo)
        try:
            page.wait_for_function(
                "() => /Photo checked|could not be checked/.test(document.querySelector('p[role=status]').textContent)",
                timeout=420_000,
            )
        except Exception as e:
            lines.append(f"timed out: {e}")
        status = page.locator("p[role=status]").inner_text()
        page.get_by_role("button", name="Start the reset").click()
        hints = []
        while page.get_by_role("button", name="None here").count():
            hints += page.locator(".hint").all_inner_texts()
            page.get_by_role("button", name="None here").click()
        page.get_by_role("button", name="Close without saving").click()
        lines.append(f"{photo}: {status} | {hints}")
    # Raw scores for the app's own labels, to tune the cut-off.
    import base64, json, pathlib, re
    source = pathlib.Path("crates/core/src/vision.rs").read_text()
    labels = re.findall(r'\(\s*"([^"]+)",\s*"', source) + ["a cat", "a dog"]
    for photo in photos:
        url = "data:image/jpeg;base64," + base64.b64encode(open(photo, "rb").read()).decode()
        raw = page.evaluate("""([image, labels]) => new Promise(ok => {
            const w = new Worker('./ai-worker.js', { type: 'module' });
            w.onmessage = ({ data }) => { if (!data.progress) { w.terminate(); ok(data.error || data.result); } };
            w.postMessage({ image, labels });
        })""", [url, labels])
        top = [(d["label"], round(d["score"], 2)) for d in json.loads(raw)[:14]]
        lines.append(f"raw {photo} ({len(labels)} labels): {top}")
server.shutdown()
failed = not any("In your photo" in x for x in lines)
print("::warning title=vision::" + "%0A".join(x.replace("%", "%25").replace("\n", " ") for x in lines))
sys.exit(1 if failed else 0)
