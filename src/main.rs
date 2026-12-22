mod slide2;
mod slide3;

use ab_glyph::{Font, FontVec, ScaleFont};
use axum::{
    extract::{DefaultBodyLimit, Multipart},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::post,
    Router,
};
use image::{imageops, imageops::FilterType, DynamicImage, GrayImage, Luma, Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};
use std::{collections::HashMap, io::Cursor};
use tower_http::services::ServeDir;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Rgb = [u8; 3];

const W: u32 = 1920;
const H: u32 = 1080;
const WHITE: Rgb = [255, 255, 255];
const TEAL: Rgb = [14, 222, 173];
const CYAN: Rgb = [7, 140, 190];
const BLUE: Rgb = [8, 22, 205];
const NAVY: Rgb = [2, 10, 24];

const GLOW: f32 = 0.18; // kekuatan cahaya putih, 0.0 = mati
// Penebalan title. Jika title.ttf sudah Bold, sisakan [(0, 0)] dan ubah angka 5 jadi 1.
const TITLE_STROKE: [(i32, i32); 5] = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)];

#[tokio::main]
async fn main() -> Result<(), Error> {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let app = Router::new()
        .route("/generate", post(generate))
        .merge(slide2::routes()) 
        .merge(slide3::routes())
        .fallback_service(ServeDir::new("frontend/dist").append_index_html_on_directories(true))
        .layer(DefaultBodyLimit::max(4_500_000));
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    println!("Buka http://0.0.0.0:{port}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn generate(form: Multipart) -> impl IntoResponse {
    match build(form).await {
        Ok(png) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Gagal: {e}")).into_response(),
    }
}

async fn build(mut form: Multipart) -> Result<Vec<u8>, Error> {
    let mut text: HashMap<String, String> = HashMap::new();
    let (mut shot, mut bg, mut logos) = (None, None, Vec::new());
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or("").to_string();
        let data = field.bytes().await?;
        if data.is_empty() {
            continue;
        }
        match name.as_str() {
            "shot" => shot = Some(image::load_from_memory(&data)?),
            "bg" => bg = Some(image::load_from_memory(&data)?),
            "logo" => logos.push(image::load_from_memory(&data)?),
            _ => {
                text.insert(name, String::from_utf8(data.to_vec())?);
            }
        }
    }
    let shot = shot.ok_or("screenshot belum diupload")?;
    let bg = match bg {
        Some(b) => b,
        None => image::open("assets/background.png").map_err(|e| format!("background: {e}"))?,
    };
    let title_font = load_font("assets/title.ttf")?;
    let heading_font = load_font("assets/heading.ttf")?;
    let desc_font = load_font("assets/desc.ttf")?;
    let get = |k: &str| text.get(k).map(String::as_str).unwrap_or("");
    let num = |k: &str, d: f32| get(k).parse::<f32>().unwrap_or(d);

    // 1. Background: blur lalu digelapkan dengan warna navy
    let mut base = bg.resize_to_fill(W, H, FilterType::Lanczos3);
    let blur = num("blur", 6.0);
    if blur > 0.0 {
        base = base
            .resize_exact(W / 4, H / 4, FilterType::Triangle)
            .blur(blur / 4.0)
            .resize_exact(W, H, FilterType::Triangle);
    }
        // 1. Background dipakai apa adanya
    let mut canvas = bg.resize_to_fill(W, H, FilterType::Lanczos3).to_rgba8();

    // 2. Screenshot, memudar ke kanan
    let scale = (1236.0 / shot.width() as f32).max(624.0 / shot.height() as f32);
    let w = ((shot.width() as f32 * scale).ceil() as u32).max(1236);
    let h = ((shot.height() as f32 * scale).ceil() as u32).max(624);
    let mut s = shot
        .resize_exact(w, h, FilterType::Lanczos3)
        .crop_imm(0, 0, 1236, 624) // mulai dari kiri atas
        .to_rgba8();
    for (x, _, p) in s.enumerate_pixels_mut() {
        let t = ((x as f32 - 686.0) / 550.0).clamp(0.0, 1.0);
        p[3] = (p[3] as f32 * (1.0 - t).powf(1.3)) as u8;
    }
    imageops::overlay(&mut canvas, &s, 84, 169);

    // 3. Kotak nama aplikasi dengan garis gradasi
    let border = |x: u32| gradient(x, 84, 458, &[TEAL, TEAL, CYAN, BLUE]);
    for x in 84..=458 {
        for t in 0..3 {
            blend(canvas.get_pixel_mut(x, 91 + t), border(x), 1.0);
            blend(canvas.get_pixel_mut(x, 141 + t), border(x), 1.0);
        }
    }
    for y in 91..144 {
        for t in 0..3 {
            blend(canvas.get_pixel_mut(84 + t, y), TEAL, 1.0);
            blend(canvas.get_pixel_mut(456 + t, y), BLUE, 1.0);
        }
    }

    // 4. Garis pemisah: gradasi dan memudar di ujung kanan
    for x in 87..1320u32 {
        let color = gradient(x, 87, 1320, &[TEAL, CYAN, BLUE]);
        let alpha = ((1320 - x) as f32 / 300.0).min(1.0);
        for y in 829..838 {
            blend(canvas.get_pixel_mut(x, y), color, alpha);
        }
    }

    // Kondisi sebelum teks dan logo, dipakai untuk membuat glow
    let before = canvas.clone();

    // 5. Teks. Ukuran font dihitung dari lebar teks pada contoh.
    let title = get("title");
    let size = fit(&title_font, "Jernih-App", 166.0).min(fit(&title_font, title, 350.0));
    let x = 263 - text_size(size, &title_font, title).0 as i32 / 2;
    for (dx, dy) in TITLE_STROKE {
        write(&mut canvas, &title_font, title, x + dx - 1, 106 + dy, size, |_| TEAL);
    }

    let size = fit(&heading_font, "Upscaler Dibangun menggunakan", 618.0);
    for (i, line) in get("heading").lines().take(2).enumerate() {
        let s = size.min(fit(&heading_font, line, 720.0));
        write(&mut canvas, &heading_font, line, 90, 871 + i as i32 * 47, s, |_| WHITE);
    }
    let line = get("highlight");
    let s = size.min(fit(&heading_font, line, 720.0));
    let end = 93 + text_size(s, &heading_font, line).0;
    write(&mut canvas, &heading_font, line, 93, 963, s, |x| {
        gradient(x, 93, end, &[TEAL, CYAN, BLUE, BLUE])
    });

    let size = fit(&desc_font, "Di Browser Pengguna Tanpa Perlu Mengunggah Data Ke Server.", 787.0);
    for (i, line) in get("desc").lines().take(5).enumerate() {
        let s = size.min(fit(&desc_font, line, 990.0));
        write(&mut canvas, &desc_font, line, 876, 875 + i as i32 * 33, s, |_| WHITE);
    }

    // 6. Logo pada lima posisi tetap, sesuai urutan upload
    let slots = [
        (1346, 392, 210, 39),
        (1618, 376, 219, 64),
        (1348, 471, 215, 63),
        (1621, 489, 218, 49),
        (1476, 570, 226, 77),
    ];
    for (logo, (x, y, w, h)) in logos.iter().zip(slots) {
        let mut r = trim(logo).resize(w, h, FilterType::Lanczos3).to_rgba8();
        // Tulisan hitam/abu-abu pada logo diubah jadi putih
        for p in r.pixels_mut() {
            let max = p[0].max(p[1]).max(p[2]);
            let min = p[0].min(p[1]).min(p[2]);
            if max < 140 && max - min < 30 {
                (p[0], p[1], p[2]) = (255, 255, 255);
            }
        }
        let dx = (w - r.width()) as i64 / 2;
        let dy = (h - r.height()) as i64 / 2;
        imageops::overlay(&mut canvas, &r, x + dx, y + dy);
    }

    add_glow(&mut canvas, &before, GLOW);

    let mut png = Cursor::new(Vec::new());
    canvas.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}

/// Cahaya putih lembut di sekeliling elemen yang digambar setelah `before`.
fn add_glow(canvas: &mut RgbaImage, before: &RgbaImage, opacity: f32) {
    let mask = GrayImage::from_fn(W, H, |x, y| {
        let (a, b) = (canvas.get_pixel(x, y), before.get_pixel(x, y));
        let diff = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        Luma([(diff as u32 * 4).min(255) as u8])
    });
    let small = imageops::resize(&mask, W / 4, H / 4, FilterType::Triangle);
    let soft = imageops::blur(&small, 5.0); // lebar sebaran cahaya
    let soft = imageops::resize(&soft, W, H, FilterType::Triangle);
    for (x, y, p) in canvas.enumerate_pixels_mut() {
        let glow = (soft.get_pixel(x, y)[0] as f32 / 255.0 * 2.5).min(1.0);
        let outside = 1.0 - mask.get_pixel(x, y)[0] as f32 / 255.0;
        blend(p, WHITE, glow * opacity * outside);
    }
}

fn load_font(path: &str) -> Result<FontVec, Error> {
    let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(FontVec::try_from_vec(data).map_err(|e| format!("{path}: {e}"))?)
}

fn blend(p: &mut Rgba<u8>, c: Rgb, a: f32) {
    for i in 0..3 {
        p[i] = (p[i] as f32 * (1.0 - a) + c[i] as f32 * a).round() as u8;
    }
}

fn gradient(x: u32, from: u32, to: u32, stops: &[Rgb]) -> Rgb {
    let t = (x.saturating_sub(from) as f32 / to.saturating_sub(from).max(1) as f32).min(1.0);
    let pos = t * (stops.len() - 1) as f32;
    let i = (pos as usize).min(stops.len() - 2);
    let f = pos - i as f32;
    std::array::from_fn(|c| (stops[i][c] as f32 * (1.0 - f) + stops[i + 1][c] as f32 * f) as u8)
}

/// Ukuran font agar `text` selebar `width` piksel.
fn fit(font: &FontVec, text: &str, width: f32) -> f32 {
    100.0 * width / text_size(100.0, font, text).0.max(1) as f32
}

/// Tulis teks; `top` adalah posisi atas huruf kapital.
fn write(
    canvas: &mut RgbaImage,
    font: &FontVec,
    text: &str,
    x: i32,
    top: i32,
    size: f32,
    color: impl Fn(u32) -> Rgb,
) {
    let ascent = font.as_scaled(size).ascent();
    let h = font
        .glyph_id('H')
        .with_scale_and_position(size, ab_glyph::point(0.0, ascent));
    let offset = font.outline_glyph(h).map_or(0.0, |g| g.px_bounds().min.y);
    let mut mask = GrayImage::new(W, H);
    draw_text_mut(&mut mask, Luma([255]), x, top - offset.round() as i32, size, font, text);
    for (px, py, m) in mask.enumerate_pixels() {
        if m[0] > 0 {
            blend(canvas.get_pixel_mut(px, py), color(px), m[0] as f32 / 255.0);
        }
    }
}

/// Buang tepi transparan supaya ukuran logo pas.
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