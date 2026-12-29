import { Florence2ForConditionalGeneration, AutoProcessor, AutoModelForVision2Seq, RawImage, load_image, env } from 'https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.7.2';
env.allowLocalModels = false;
env.backends.onnx.wasm.numThreads = 1;
const sizes = {};
const progress_callback = p => { if (p.status === 'progress' && p.total) sizes[p.file] = p.total; };
self.onmessage = async ({ data }) => {
  try {
    const t0 = performance.now();
    const image = await load_image(data.image);
    const out = [];
    if (data.kind === 'tiles') {
      const id = 'onnx-community/Florence-2-base-ft';
      const model = await Florence2ForConditionalGeneration.from_pretrained(id, { dtype: 'q8', progress_callback });
      const processor = await AutoProcessor.from_pretrained(id);
      const w = image.width, h = image.height, cw = Math.round(w * 0.55), ch = Math.round(h * 0.55);
      for (const [x, y] of [[0, 0], [w - cw, 0], [0, h - ch], [w - cw, h - ch]]) {
        const tile = await image.crop([x, y, x + cw - 1, y + ch - 1]);
        for (const task of ['<OD>', '<DENSE_REGION_CAPTION>']) {
          const inputs = await processor(tile, processor.construct_prompts(task));
          const ids = await model.generate({ ...inputs, max_new_tokens: 300 });
          const text = processor.batch_decode(ids, { skip_special_tokens: false })[0];
          out.push(processor.post_process_generation(text, task, tile.size)[task].labels.join(', '));
        }
      }
    } else {
      const id = data.kind;
      const model = await AutoModelForVision2Seq.from_pretrained(id, { dtype: { embed_tokens: 'fp16', vision_encoder: 'q4', decoder_model_merged: 'q4' }, progress_callback });
      const processor = await AutoProcessor.from_pretrained(id);
      for (const q of data.questions) {
        const prompt = processor.apply_chat_template([{ role: 'user', content: [{ type: 'image' }, { type: 'text', text: q }] }], { add_generation_prompt: true });
        const inputs = await processor(prompt, [image], { do_image_splitting: false });
        const ids = await model.generate({ ...inputs, max_new_tokens: 120, do_sample: false, repetition_penalty: 1.15 });
        out.push(processor.batch_decode(ids.slice(null, [inputs.input_ids.dims.at(-1), null]), { skip_special_tokens: true })[0]);
      }
    }
    self.postMessage({ out, sizes, seconds: Math.round((performance.now() - t0) / 1000) });
  } catch (e) { self.postMessage({ error: String((e && e.message) || e), sizes }); }
};
