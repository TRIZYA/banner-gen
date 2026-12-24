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

fn decode_many(bytes: &[u8]) -> Result<Vec<DynamicImage>, String> {
    let mut images = Vec::new();
    let mut offset = 0;
    while offset < bytes.len() {
        if offset + 4 > bytes.len() { return Err("Data logo tidak lengkap".into()); }
        let length = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        offset += 4;
        if offset + length > bytes.len() { return Err("Data logo rusak".into()); }
        images.push(decode(&bytes[offset..offset + length])?);
        offset += length;
    }
    Ok(images)
}

#[wasm_bindgen]
pub fn generate_slide1(shot: &[u8], bg: &[u8], title_font: &[u8], heading_font: &[u8], desc_font: &[u8], title: &str, heading: &str, highlight: &str, desc: &str, logos: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shot = decode(shot).map_err(|e| JsValue::from_str(&e))?;
    let bg = decode(bg).map_err(|e| JsValue::from_str(&e))?;
    let fonts = [title_font, heading_font, desc_font].map(|bytes| FontVec::try_from_vec(bytes.to_vec()).map_err(|e| JsValue::from_str(&format!("Gagal membaca font: {e}"))));
    let fonts = fonts.into_iter().collect::<Result<Vec<_>, _>>()?;
    let logos = decode_many(logos).map_err(|e| JsValue::from_str(&e))?;
    slide1::render(&shot, &bg, &fonts[0], &fonts[1], &fonts[2], title, heading, highlight, desc, &logos).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn generate_slide2(shot: &[u8], bg: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shot = decode(shot).map_err(|e| JsValue::from_str(&e))?;
    let bg = decode(bg).map_err(|e| JsValue::from_str(&e))?;
    slide2::render(&shot, &bg).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn generate_slide3(shot1: &[u8], shot2: &[u8], shot3: &[u8], bg: &[u8], logos: &[u8]) -> Result<Vec<u8>, JsValue> {
    let shots = [decode(shot1), decode(shot2), decode(shot3)];
    let shots = shots.into_iter().collect::<Result<Vec<_>, _>>().map_err(|e| JsValue::from_str(&e))?;
    let bg = decode(bg).map_err(|e| JsValue::from_str(&e))?;
    let logos = decode_many(logos).map_err(|e| JsValue::from_str(&e))?;
    slide3::render([&shots[0], &shots[1], &shots[2]], &logos, &bg).map_err(|e| JsValue::from_str(&e))
}