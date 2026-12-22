# Banner Generator (banner-gen)

Aplikasi web untuk membuat 3 slide presentasi proyek (PNG 1920×1080) dari screenshot, logo, background, dan teks.

## Tech stack
- Frontend: Vite + JavaScript biasa (tanpa framework)
- Backend: Rust, Axum, `image`, `imageproc`, `ab_glyph`
- Deploy: Docker di Vercel (`Dockerfile.vercel`)

## Slide
| Slide | Isi | Endpoint |
|---|---|---|
| 1 | Nama aplikasi, screenshot memudar, logo, judul, sorotan, deskripsi | `POST /generate` |
| 2 | Screenshot besar di atas background2 | `POST /generate2` |
| 3 | Tiga screenshot dan logo | `POST /generate3` |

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
cd frontend && npm install && npm run dev  # frontend, port 5173
```

## Catatan
- Font komersial (Franklin Gothic, Humanst521) disediakan sendiri dan tidak di-commit ke repo publik.
- Vercel membatasi request dan response 4,5 MB.
