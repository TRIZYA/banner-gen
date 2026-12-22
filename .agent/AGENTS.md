# AGENTS.md — banner-gen

Baca `README.md`, `UI.md`, dan `ROADMAP.md` sebelum bekerja. Periksa kode aktual; jangan berasumsi sesuai dokumen.

## Alur kerja
Inspect → Plan → Implement → Preview → Evaluate → Refine → Verify

## Perintah
- Backend: `cargo run --release` (port 3000), cek dengan `cargo check`.
- Frontend (di `frontend/`): `npm run dev` (port 5173), `npm run build` hanya di akhir.
- Cek dulu apakah server sudah jalan; pakai HMR, jangan jalankan server kedua.

## Live preview wajib
1. Ambil screenshot sebelum mengubah kode.
2. Edit, lalu screenshot ulang pada lebar 360, 768, dan 1280px, tema terang dan gelap.
3. Periksa console, error fetch, fokus keyboard, dan scroll horizontal.
4. Jika tidak punya alat browser, katakan terus terang bahwa verifikasi visual belum dilakukan.

## Batasan
Boleh tanpa bertanya: membaca file, mengubah `frontend/`, menjalankan server dan pemeriksaan.

Tanya dulu: menambah dependency, mengubah file `.rs`, `Cargo.toml`, `Dockerfile.vercel`, deploy, commit, push.

Jangan pernah:
- mengubah hasil gambar (posisi, warna, font slide) saat mengerjakan UI;
- mengganti nama field atau endpoint;
- commit font, `.env`, atau token;
- menghapus isi `assets/`;
- mengaku sudah menguji sesuatu yang belum dijalankan.

## Selesai jika
Ketiga slide masih bisa dibuat dan diunduh, UI sesuai `UI.md`, dan laporan menyebut file yang diubah, apa yang diperiksa, serta yang belum.
