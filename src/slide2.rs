use image::{imageops, imageops::FilterType, GrayImage, Luma};
use std::io::Cursor;

const X: u32 = 62;
const Y: u32 = 109;
const WIDTH: u32 = 1796;
const HEIGHT: u32 = 862;
const GLOW: f32 = 0.3; // shading putih di sekitar screenshot 

pub fn render(shot: &image::DynamicImage, bg: &image::DynamicImage) -> Result<Vec<u8>, String> {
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
    canvas.write_to(&mut png, image::ImageFormat::Png).map_err(|e| e.to_string())?;
        Ok(png.into_inner())
}