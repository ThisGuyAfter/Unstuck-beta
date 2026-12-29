import { Florence2ForConditionalGeneration, AutoProcessor, load_image, env } from 'https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.7.2';
env.allowLocalModels = false;
env.backends.onnx.wasm.numThreads = 1;
const sizes = {};
self.onmessage = async ({ data }) => {
  try {
    const id = 'onnx-community/Florence-2-base-ft';
    const progress_callback = p => { if (p.status === 'progress' && p.total) sizes[p.file] = p.total; };
    const model = await Florence2ForConditionalGeneration.from_pretrained(id, { dtype: data.dtype, progress_callback });
    const processor = await AutoProcessor.from_pretrained(id);
    const image = await load_image(data.image);
    const out = {};
    for (const task of ['<OD>', '<DENSE_REGION_CAPTION>', '<MORE_DETAILED_CAPTION>']) {
      const t = performance.now();
      const inputs = await processor(image, processor.construct_prompts(task));
      const ids = await model.generate({ ...inputs, max_new_tokens: 400 });
      const text = processor.batch_decode(ids, { skip_special_tokens: false })[0];
      out[task] = [processor.post_process_generation(text, task, image.size)[task], Math.round((performance.now() - t) / 1000) + 's'];
    }
    self.postMessage({ out, sizes });
  } catch (e) { self.postMessage({ error: String((e && e.message) || e), sizes }); }
};
