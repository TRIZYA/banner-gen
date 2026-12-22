# UI.md — Neumorphism Putih / Hitam

Monokrom, dua tema: terang (putih) dan gelap (hitam). Merah hanya untuk error. Gaya ini hanya untuk antarmuka web, **bukan** untuk gambar slide hasil generate.

## Token
```css
:root {
  --bg: #E8E8EC; --text: #141416; --muted: #55555C;
  --light: #FFFFFF; --shade: #C3C3CA; --danger: #B42318;
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) {
  --bg: #1B1B1E; --text: #F2F2F4; --muted: #A9A9B2;
  --light: #27272B; --shade: #0E0E10; --danger: #FF8A80;
} }
:root[data-theme="dark"] {
  --bg: #1B1B1E; --text: #F2F2F4; --muted: #A9A9B2;
  --light: #27272B; --shade: #0E0E10; --danger: #FF8A80;
}
:root {
  --raised: 8px 8px 16px var(--shade), -8px -8px 16px var(--light);
  --pressed: inset 4px 4px 8px var(--shade), inset -4px -4px 8px var(--light);
  --r-card: 24px; --r-control: 14px;
}
```
Latar tidak memakai #FFF atau #000 murni karena bayangan neumorphism akan hilang.

## Komponen
- Latar kartu sama dengan `--bg`; bentuk dibuat oleh bayangan.
- Kartu: `--raised`, radius 24px, padding 24px.
- Input, textarea: `--pressed`, radius 14px, tinggi minimal 44px, textarea tidak bisa di-resize.
- Tombol: `--raised`; saat ditekan `--pressed`. Tombol Generate: latar `--text`, teks `--bg`.
- Unggah file: area drag and drop dengan nama file, thumbnail, dan tombol hapus.
- Logo: daftar thumbnail bernomor 1–5 yang bisa diurutkan.
- Fokus keyboard: `outline: 2px solid var(--text); outline-offset: 2px`.
- Font: system-ui. Transisi 150ms, matikan jika `prefers-reduced-motion`.

## Layout
- Desktop (≥1024px): form di kiri, preview 3 slide di kanan (sticky).
- Mobile: satu kolom, preview di bawah form.
- Kelompok form: **Screenshot · Logo · Background · Teks**.
- Tombol ganti tema di kanan atas; pilihan disimpan di localStorage.

## State
Kosong (placeholder 16:9), loading per slide, sukses (preview dan unduh), error (pesan jelas, input tetap ada).

## Aksesibilitas
Kontras teks minimal 4.5:1, semua input berlabel, drag and drop dan urutan logo juga bisa lewat keyboard.
