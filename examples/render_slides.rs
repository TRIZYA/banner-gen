use banner_gen::{generate_slide1, generate_slide2, generate_slide3};
use std::fs;

fn read(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn main() {
    fs::create_dir_all("target/native-render").unwrap();
    let shot = read("baseline/slide1.png");
    let shot2 = read("baseline/slide2.png");
    let shot3 = read("baseline/slide3.png");
    let bg1 = read("frontend/public/assets/background.png");
    let bg2 = read("frontend/public/assets/background2.png");
    let bg3 = read("frontend/public/assets/background3.png");
    let title_font = read("frontend/public/assets/Cabin.ttf");
    let heading_font = read("frontend/public/assets/LibreFranklin-SemiBold.ttf");
    let desc_font = read("frontend/public/assets/LibreFranklin-Medium.ttf");

    let slide1 = generate_slide1(
        &shot,
        &bg1,
        &title_font,
        &heading_font,
        &desc_font,
        "Baseline App",
        "Baseline Heading",
        "Baseline Highlight",
        "Baseline description",
        &shot2,
    ).unwrap();
    let slide2 = generate_slide2(&shot2, &bg2).unwrap();
    let slide3 = generate_slide3(&shot, &shot2, &shot3, &bg3, &shot).unwrap();
    fs::write("target/native-render/slide1.png", slide1).unwrap();
    fs::write("target/native-render/slide2.png", slide2).unwrap();
    fs::write("target/native-render/slide3.png", slide3).unwrap();
}
