# Rustspotify v1.0.0

## What’s new

- One-Click Theme Switcher (Obsidian Emerald, Carbon Indigo, Graphite Cyan, OLED Mono) with JSON/CSS import & export.
- Instant Lyric Card Studio (1080×1350 PNG), Desktop Floating Lyrics, and offline dual-line romanization (KR / JP / RU).
- Live Wrapped local stats + PNG share card, 1-Click Lite / Potato Mode, and Smart Focus Pomodoro timer with auto-fade.

Rilis perdana **Rustspotify** — klien Spotify desktop berbasis Rust dengan tema default **Obsidian Emerald**, identitas visual baru (`R • ustspotify` + ikon monogram `R`), serta 9 fitur baru di atas fondasi Rustify (MIT).

## Fitur Baru v1.0.0
- **One-Click Theme Switcher** — pilih langsung **Obsidian Emerald**, **Carbon Indigo**, **Graphite Cyan**, atau **OLED Mono** di *Settings → Appearance* (tersimpan ke `custom.css` dengan hot-reload).
- **Theme Import / Export (`.json` / `.css`)** — ekspor dan impor tema kustom lewat folder `%LOCALAPPDATA%\rustspotify\themes\`.
- **Instant Lyric Card Studio (PNG)** — simpan 1–3 baris lirik aktif menjadi poster `1080×1350 PNG` beresolusi tinggi dengan cover album dan tema aktif.
- **Desktop Floating Lyrics (Always-on-Top)** — tombol **Float** di panel lirik untuk membuka tampilan lirik ringkas *always-on-top*.
- **Dual-Line Lyrics (Romanisasi Offline)** — romanisasi otomatis untuk lirik Korea (Hangul), Jepang (Kana), dan Rusia (Cyrillic) tanpa request jaringan.
- **Live Wrapped (Statistik Lokal Privat)** — total waktu dengar, jumlah *play*, *daily streak*, grafik aktivitas 24 jam, *Top Tracks*, dan *Top Artists* di `stats.json`.
- **Live Wrapped Share Card (PNG)** — ekspor ringkasan Live Wrapped ke poster `1080×1350 PNG`.
- **1-Click Lite / Potato Mode** — preset hemat resource 1-klik (30 fps, tanpa blur/canvas/spectrum, cover kecil) untuk laptop spek rendah, lengkap dengan pemulihan pengaturan sebelumnya.
- **Smart Focus Timer (Pomodoro + Auto-Fade)** — preset `15/3`, `25/5`, dan `50/10` dengan *fade-out* volume otomatis 8 detik sebelum istirahat.

## Perubahan Branding & Keamanan
- Nama aplikasi, judul jendela, `app_id`, installer, tray/MPRIS, dan folder data dipisahkan ke `RustSpotify` (`%LOCALAPPDATA%\rustspotify`).
- Auto-updater upstream `Davidonchik/rustify` dimatikan.
- Seluruh lisensi wajib dipertahankan: **MIT** (`LICENSE`), **MIT / Apache-2.0** (`vendor/rust-glass`), dan **CC BY-NC-SA 4.0** (`crates/rustify-core/src/playplay/data/NOTICE.md`).
