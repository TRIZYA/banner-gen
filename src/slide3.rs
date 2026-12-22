use axum::{extract::Multipart, http::{header, StatusCode}, response::IntoResponse, routing::post, Router};
use image::{imageops, imageops::FilterType, DynamicImage, Rgba, RgbaImage};
use std::{collections::HashMap, io::Cursor};

type Error = Box<dyn std::error::Error + Send + Sync>;
const GLOW: f32 = 0.2;
const LOGO_GLOW: f32 = 0.35; // kekuatan cahaya di belakang logo

pub fn routes() -> Router {
    Router::new().route("/generate3", post(generate))
}

async fn generate(form: Multipart) -> impl IntoResponse {
    match build(form).await {
        Ok(png) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Gagal: {e}")).into_response(),
    }
}

async fn build(mut form: Multipart) -> Result<Vec<u8>, Error> {
    let mut files: HashMap<String, DynamicImage> = HashMap::new();
    let mut logos = Vec::new();
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or("").to_string();
        let data = field.bytes().await?;
        if data.is_empty() {
            continue;
        }
        let img = image::load_from_memory(&data)?;
        if name == "logo" {
            logos.push(img);
        } else {
            files.insert(name, img);
        }
    }
    let bg = match files.remove("bg") {
        Some(b) => b,
        None => image::open("assets/background3.png")
            .map_err(|e| format!("assets/background3.png: {e}"))?,
    };
    let mut canvas = bg.resize_to_fill(1920, 1080, FilterType::Lanczos3).to_rgba8();
    let mut layer = RgbaImage::new(1920, 1080);

    // Tiga screenshot: kiri atas, kiri bawah, kanan bawah
    let boxes = [("shot1", 74, 79, 840, 404), ("shot2", 71, 593, 838, 404), ("shot3", 979, 593, 841, 405)];
    for (name, x, y, w, h) in boxes {
        let shot = files.get(name).ok_or(format!("{name} belum diupload"))?;
        let scale = (w as f32 / shot.width() as f32).max(h as f32 / shot.height() as f32);
        let sw = ((shot.width() as f32 * scale).ceil() as u32).max(w);
        let sh = ((shot.height() as f32 * scale).ceil() as u32).max(h);
        let fitted = shot
            .resize_exact(sw, sh, FilterType::Lanczos3)
            .crop_imm(0, 0, w, h)
            .to_rgba8();
        imageops::overlay(&mut layer, &fitted, x, y);
    }

    // Logo mengikuti urutan upload di slide 1
    let slots = [(1060, 108, 310, 56), (1447, 73, 318, 94), (1059, 240, 303, 88), (1448, 223, 308, 80), (1261, 373, 310, 94)];
    for (logo, (x, y, w, h)) in logos.iter().zip(slots) {
        let mut r = trim(logo).resize(w, h, FilterType::Lanczos3).to_rgba8();
        for p in r.pixels_mut() {
            let max = p[0].max(p[1]).max(p[2]);
            let min = p[0].min(p[1]).min(p[2]);
            if max < 140 && max - min < 30 {
                (p[0], p[1], p[2]) = (255, 255, 255);
            }
        }
        let dx = (w - r.width()) as i64 / 2;
        let dy = (h - r.height()) as i64 / 2;
        imageops::overlay(&mut layer, &r, x + dx, y + dy);
    }

    // Shading putih lembut di belakang screenshot dan logo
    let white = RgbaImage::from_fn(480, 270, |x, y| {
        Rgba([255, 255, 255, layer.get_pixel(x * 4, y * 4)[3]])
    });
    let mut soft = imageops::resize(&imageops::blur(&white, 7.0), 1920, 1080, FilterType::Triangle);
    for p in soft.pixels_mut() {
        p[3] = (p[3] as f32 * GLOW) as u8;
    }
    imageops::overlay(&mut canvas, &soft, 0, 0);
    imageops::overlay(&mut canvas, &layer, 0, 0);

        // Shading putih lembut di belakang screenshot dan logo
    let white = RgbaImage::from_fn(480, 270, |x, y| {
        Rgba([255, 255, 255, layer.get_pixel(x * 4, y * 4)[3]])
    });
    let mut soft = imageops::resize(&imageops::blur(&white, 7.0), 1920, 1080, FilterType::Triangle);
    for (x, y, p) in soft.enumerate_pixels_mut() {
        // Area logo (kanan atas) diberi cahaya lebih kuat
        let (boost, opacity) = if x > 960 && y < 520 {
            (3.0, LOGO_GLOW)
        } else {
            (1.0, GLOW)
        };
        p[3] = ((p[3] as f32 * boost).min(255.0) * opacity) as u8;
    }
    imageops::overlay(&mut canvas, &soft, 0, 0);
    imageops::overlay(&mut canvas, &layer, 0, 0);

    let mut png = Cursor::new(Vec::new());
    canvas.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}

fn trim(img: &DynamicImage) -> DynamicImage {
    let rgba = img.to_rgba8();
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in rgba.enumerate_pixels() {
        if p[3] > 10 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    if x0 == u32::MAX {
        return img.clone();
    }
    img.crop_imm(x0, y0, x1 - x0 + 1, y1 - y0 + 1)
}