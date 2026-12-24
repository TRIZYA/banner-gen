import init, { generate_slide1, generate_slide2, generate_slide3 } from './wasm/banner_gen.js';

let ready;

self.onmessage = async ({ data }) => {
  try {
    ready ??= init();
    await ready;
    const bytes = (value) => new Uint8Array(value || 0);
    const result = data.kind === 'slide1'
      ? generate_slide1(bytes(data.shot), bytes(data.bg), bytes(data.titleFont), bytes(data.headingFont), bytes(data.descFont), data.title, data.heading, data.highlight, data.desc, bytes(data.logos))
      : data.kind === 'slide2'
        ? generate_slide2(bytes(data.shot), bytes(data.bg))
        : generate_slide3(bytes(data.shot1), bytes(data.shot2), bytes(data.shot3), bytes(data.bg), bytes(data.logos));
    self.postMessage({ id: data.id, result }, [result.buffer]);
  } catch (error) {
    self.postMessage({ id: data.id, error: error instanceof Error ? error.message : String(error) });
  }
};
