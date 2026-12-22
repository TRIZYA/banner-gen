use axum::{
    extract::Multipart,
    http::{header, StatusCode},
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use image::{imageops, imageops::FilterType, GrayImage, Luma};
use std::io::Cursor;

type Error = Box<dyn std::error::Error + Send + Sync>;

// Posisi dan ukuran screenshot pada kanvas 1920x1080
const X: u32 = 62;
const Y: u32 = 109;
const WIDTH: u32 = 1796;
const HEIGHT: u32 = 862;
const GLOW: f32 = 0.3; // shading putih di sekitar screenshot 

pub fn routes() -> Router {
    Router::new()
        .route("/slide2", get(|| async { Html(PAGE) }))
        .route("/generate2", post(generate))
}

async fn generate(form: Multipart) -> impl IntoResponse {
    match build(form).await {
        Ok(png) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Gagal: {e}")).into_response(),
    }
}

async fn build(mut form: Multipart) -> Result<Vec<u8>, Error> {
    let (mut shot, mut bg) = (None, None);
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or("").to_string();
        let data = field.bytes().await?;
        if data.is_empty() {
            continue;
        }
        match name.as_str() {
            "shot" => shot = Some(image::load_from_memory(&data)?),
            "bg" => bg = Some(image::load_from_memory(&data)?),
            _ => {}
        }
    }
    let shot = shot.ok_or("screenshot belum diupload")?;
    let bg = match bg {
        Some(b) => b,
        None => image::open("assets/background2.png")
            .map_err(|e| format!("assets/background2.png: {e}"))?,
    };

    let mut canvas = bg.resize_to_fill(1920, 1080, FilterType::Lanczos3).to_rgba8();

    // Cahaya lembut di belakang screenshot
    let mask = GrayImage::from_fn(480, 270, |x, y| {
        let inside = (X..X + WIDTH).contains(&(x * 4)) && (Y..Y + HEIGHT).contains(&(y * 4));
        Luma([if inside { 255 } else { 0 }])
    });
    let soft = imageops::blur(&mask, 9.0);
    let soft = imageops::resize(&soft, 1920, 1080, FilterType::Triangle);
    for (x, y, p) in canvas.enumerate_pixels_mut() {
        let a = soft.get_pixel(x, y)[0] as f32 / 255.0 * GLOW;
        for i in 0..3 {
            p[i] = (p[i] as f32 * (1.0 - a) + 255.0 * a) as u8;
        }
    }

    // Screenshot: penuhi kotak, bagian atas dipertahankan
    let scale = (WIDTH as f32 / shot.width() as f32).max(HEIGHT as f32 / shot.height() as f32);
    let w = ((shot.width() as f32 * scale).ceil() as u32).max(WIDTH);
    let h = ((shot.height() as f32 * scale).ceil() as u32).max(HEIGHT);
    let fitted = shot
        .resize_exact(w, h, FilterType::Lanczos3)
        .crop_imm(0, 0, WIDTH, HEIGHT)
        .to_rgba8();
    imageops::overlay(&mut canvas, &fitted, X as i64, Y as i64);

    let mut png = Cursor::new(Vec::new());
    canvas.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}

const PAGE: &str = r#"<!doctype html>
<meta charset="utf-8"><title>Slide 2</title>
<style>:root{color-scheme:light dark}body{font-family:sans-serif;max-width:720px;margin:auto;padding:16px}label{display:block;margin:10px 0}input{display:block}img{max-width:100%}</style>
<h2>Slide 2</h2>
<form id="f">
<label>Screenshot<input type="file" name="shot" accept="image/*" required></label>
<label>Background2 (opsional)<input type="file" name="bg" accept="image/*"></label>
<button>Buat gambar</button>
</form>
<p id="msg"></p><img id="out"><p><a id="dl" download="slide2.png" hidden>Unduh PNG</a></p>
<script>
f.onsubmit = async e => {
  e.preventDefault();
  msg.textContent = 'Memproses…';
  const r = await fetch('/generate2', {method:'POST', body:new FormData(f)});
  if (!r.ok) { msg.textContent = await r.text(); return; }
  out.src = dl.href = URL.createObjectURL(await r.blob());
  dl.hidden = false; msg.textContent = '';
};
</script>"#;