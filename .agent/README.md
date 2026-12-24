# Banner Generator (banner-gen)

Aplikasi web untuk membuat 3 slide presentasi proyek (PNG 1920×1080) dari screenshot, logo, background, dan teks.

## Tech stack
- Frontend: Vite + JavaScript biasa (tanpa framework)
- Renderer: Rust WebAssembly, `image`, `imageproc`, `ab_glyph`
- Deploy: static Vite site di Vercel

## Slide
| Slide | Isi | Endpoint |
|---|---|---|
| 1 | Nama aplikasi, screenshot memudar, logo, judul, sorotan, deskripsi | Web Worker |
| 2 | Screenshot besar di atas background2 | Web Worker |
| 3 | Tiga screenshot dan logo | Web Worker |

Field multipart: `shot`, `shot1`, `shot2`, `shot3`, `logo` (maks. 5, urutan menentukan posisi), `bg`, `title`, `heading`, `highlight`, `desc`.

## Struktur
```text
banner-gen/
├── Cargo.toml
├── assets/       # title.ttf, heading.ttf, desc.ttf, background.png, background2.png, background3.png
├── src/          # main.rs, slide2.rs, slide3.rs
└── frontend/     # package.json, vite.config.js, index.html, src/
```

## Menjalankan
```bash
cargo run --release                        # backend, port 3000
cd frontend
npm install
npm run dev       # build WASM lalu jalankan Vite
npm run wasm      # build ulang WASM setelah mengubah file .rs
```

`npm run dev` menjalankan `wasm-pack build --target web --release` dari root
project sebelum Vite dimulai. Setelah perubahan Rust saat Vite sudah berjalan,
jalankan `npm run wasm` di terminal lain lalu refresh browser.

Untuk build deployment, jalankan `./scripts/build-vercel.sh` dari root project.

## Catatan
- Semua gambar diproses lokal di browser; server tidak menerima upload gambar.
- Font yang dipakai adalah Libre Franklin dan Cabin dari Google Fonts, berlisensi OFL.
