// Runs the vision model off the main thread. The library and model files are
// downloaded once; the photo itself is only processed here, on the device.
import { pipeline, AutoModelForVision2Seq, AutoProcessor, load_image, env } from 'https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.7.2';

env.allowLocalModels = false;
env.backends.onnx.wasm.numThreads = 1;

const seen = {};
const progress_callback = p => {
  if (p.status !== 'progress' || !p.total) return;
  seen[p.file] = [p.loaded, p.total];
  const done = Object.values(seen).reduce((a, x) => a + x[0], 0);
  self.postMessage({ progress: `Getting the model: ${Math.round(done / 1e6)} MB` });
};
const looking = () => self.postMessage({ progress: 'Looking at your photo. This can take a minute or two.' });

// Outlines things from a fixed list.
async function detect({ image, labels }) {
  const detector = await pipeline('zero-shot-object-detection', 'Xenova/owlvit-base-patch32', { dtype: 'q8', progress_callback });
  looking();
  return JSON.stringify(await detector(image, labels, { threshold: 0.05, percentage: true }));
}

// The bigger model: answers in words.
async function describe({ image }) {
  const id = 'HuggingFaceTB/SmolVLM-500M-Instruct';
  const model = await AutoModelForVision2Seq.from_pretrained(id, {
    dtype: { embed_tokens: 'fp16', vision_encoder: 'q4', decoder_model_merged: 'q4' }, progress_callback,
  });
  const processor = await AutoProcessor.from_pretrained(id);
  const picture = await load_image(image);
  looking();
  const answers = [];
  for (const question of ['List the small loose items you can see.', 'What objects are on the floor? Answer with a short list.']) {
    const prompt = processor.apply_chat_template(
      [{ role: 'user', content: [{ type: 'image' }, { type: 'text', text: question }] }], { add_generation_prompt: true });
    const inputs = await processor(prompt, [picture], { do_image_splitting: false });
    const ids = await model.generate({ ...inputs, max_new_tokens: 100, do_sample: false, repetition_penalty: 1.15 });
    answers.push(processor.batch_decode(ids.slice(null, [inputs.input_ids.dims.at(-1), null]), { skip_special_tokens: true })[0]);
  }
  return answers.join('. ');
}

self.onmessage = async ({ data }) => {
  try {
    self.postMessage({ result: await (data.labels ? detect(data) : describe(data)) });
  } catch (e) {
    self.postMessage({ error: String((e && e.message) || e) });
  }
};
