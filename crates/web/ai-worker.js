// Runs the vision model off the main thread. The library and model files are
// downloaded once; the photo itself is only processed here, on the device.
import { pipeline, env } from 'https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.7.2';

env.allowLocalModels = false;
env.backends.onnx.wasm.numThreads = 1;

self.onmessage = async ({ data }) => {
  try {
    const seen = {};
    const detector = await pipeline('zero-shot-object-detection', 'Xenova/owlvit-base-patch32', {
      dtype: 'q8',
      progress_callback: p => {
        if (p.status !== 'progress' || !p.total) return;
        seen[p.file] = [p.loaded, p.total];
        const done = Object.values(seen).reduce((a, x) => a + x[0], 0);
        self.postMessage({ progress: `Getting the model: ${Math.round(done / 1e6)} MB` });
      },
    });
    self.postMessage({ progress: 'Looking at your photo. This can take a minute.' });
    const found = await detector(data.image, data.labels, { threshold: 0.05, percentage: true });
    self.postMessage({ result: JSON.stringify(found) });
  } catch (e) {
    self.postMessage({ error: String((e && e.message) || e) });
  }
};
