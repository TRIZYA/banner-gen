mod slide1;
mod slide2;
mod slide3;

use ab_glyph::FontVec;
use image::{DynamicImage, ImageFormat, RgbaImage};
use std::io::Cursor;
use wasm_bindgen::prelude::*;

const W: u32 = 1920;
const H: u32 = 1080;

fn decode(bytes: &[u8]) -> Result<DynamicImage, String> {
    image::load_from_memory(bytes).map_err(|e| format!("Gagal membaca gambar: {e}"))
}

fn encode(canvas: RgbaImage) -> Result<Vec<u8>, String> {
    let mut out = Cursor::new(Vec::new());
    canvas.write_to(&mut out, ImageFormat::Png).map_err(|e| format!("Gagal membuat PNG: {e}"))?;
    Ok(out.into_inner())
}

fn default_background() -> DynamicImage {
    DynamicImage::ImageRgba8(RgbaImage::from_pixel(W, H, image::Rgba([2, 10, 24, 255])))
}

#[wasm_bindgen]
pub fn generate_slide1(shot: &[u8], bg: &[u8], title_font: &[u8], heading_font: &[u8], desc_font: &[u8], title: &str, heading: &str, highlight: &str, desc: &str, logos: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shot = decode(shot).map_err(|e| JsValue::from_str(&e))?;
    let bg = if bg.is_empty() { default_background() } else { decode(bg).map_err(|e| JsValue::from_str(&e))? };
    let fonts = [title_font, heading_font, desc_font].map(|bytes| FontVec::try_from_vec(bytes.to_vec()).map_err(|e| JsValue::from_str(&format!("Gagal membaca font: {e}"))));
    let fonts = fonts.into_iter().collect::<Result<Vec<_>, _>>()?;
    let logos = if logos.is_empty() { Vec::new() } else { vec![decode(logos).map_err(|e| JsValue::from_str(&e))?] };
    slide1::render(&shot, &bg, &fonts[0], &fonts[1], &fonts[2], title, heading, highlight, desc, &logos).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn generate_slide2(shot: &[u8], bg: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shot = decode(shot).map_err(|e| JsValue::from_str(&e))?;
    let bg = if bg.is_empty() { default_background() } else { decode(bg).map_err(|e| JsValue::from_str(&e))? };
    slide2::render(&shot, &bg).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn generate_slide3(shot1: &[u8], shot2: &[u8], shot3: &[u8], bg: &[u8], logos: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shots = [decode(shot1), decode(shot2), decode(shot3)];
    let shots = shots.into_iter().collect::<Result<Vec<_>, _>>().map_err(|e| JsValue::from_str(&e))?;
    let bg = if bg.is_empty() { default_background() } else { decode(bg).map_err(|e| JsValue::from_str(&e))? };
    let logos = if logos.is_empty() { Vec::new() } else { vec![decode(logos).map_err(|e| JsValue::from_str(&e))?] };
    slide3::render([&shots[0], &shots[1], &shots[2]], &logos, &bg).map_err(|e| JsValue::from_str(&e))
}