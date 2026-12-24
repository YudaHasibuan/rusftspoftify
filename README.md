<p align="center">
  <img src="assets/rustify_logo.png" width="84" alt="Rustspotify app icon">
</p>

<p align="center">
  <img src="assets/rustspotify_wordmark.png" width="460" alt="Rustspotify">
</p>

<p align="center">
  <strong>Modern Minimal Dark Spotify desktop client written in Rust — built on top of Rustify (MIT) with selectable design themes, live CSS hot-reload, and its own native audio engine.</strong>
</p>

<p align="center">
  <a href="https://github.com/YudaHasibuan/rusftspoftify/releases/latest"><img src="https://img.shields.io/badge/release-v1.0.0-10b981?style=flat-square" alt="Release v1.0.0"></a>
  <a href="https://github.com/YudaHasibuan/rusftspoftify/actions"><img src="https://img.shields.io/badge/build-GitHub%20Actions-10b981?style=flat-square&logo=githubactions&logoColor=white" alt="GitHub Actions"></a>
  <img src="https://img.shields.io/badge/default%20theme-Obsidian%20Emerald-10b981?style=flat-square" alt="Theme: Obsidian Emerald">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=flat-square" alt="Platforms">
  <img src="https://img.shields.io/badge/Rust-1.90%2B-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.90+">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-374151?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#fitur-unggulan-v100"><strong>Fitur v1.0.0</strong></a>
  &nbsp;·&nbsp;
  <a href="#tema--desain-yang-bisa-dipilih"><strong>Tema Desain</strong></a>
  &nbsp;·&nbsp;
  <a href="#cara-mengganti-tema-di-aplikasi"><strong>Cara Ganti Tema</strong></a>
  &nbsp;·&nbsp;
  <a href="#build-via-github-releases"><strong>Download &amp; Build</strong></a>
  &nbsp;·&nbsp;
  <a href="docs/design_concepts.html"><strong>Preview Interaktif (HTML)</strong></a>
</p>

> **Catatan afiliasi:** Rustspotify adalah klien Spotify independen berbasis Rust (modifikasi dari [Rustify](https://github.com/Davidonchik/rustify)) dan **tidak berafiliasi dengan Spotify AB**. Auto-updater upstream sudah dimatikan pada build ini.

---

## Fitur Unggulan v1.0.0

Selain engine native Rust, Equalizer 6/12-band, Spotify Connect, Discord RPC, dan pemutar file lokal bawaan, **Rustspotify v1.0.0** menambahkan 9 fitur baru yang tidak ada di klien upstream:

| No | Fitur | Deskripsi | Lokasi di Aplikasi |
| :-: | --- | --- | --- |
| **1** | **One-Click Theme Switcher** | Ganti 4 tema Modern Minimal Dark (**Obsidian Emerald**, **Carbon Indigo**, **Graphite Cyan**, **OLED Mono**) sekali klik tanpa edit file manual. | Settings → Appearance |
| **2** | **Theme Import / Export (`.json` / `.css`)** | Ekspor tema aktif ke `%LOCALAPPDATA%\rustspotify\themes\` untuk dibagikan, atau impor tema baru dari folder yang sama dengan validasi CSS otomatis. | Settings → Appearance |
| **3** | **Instant Lyric Card Studio (PNG)** | Render 1–3 baris lirik aktif menjadi poster **1080×1350 PNG** beresolusi tinggi dengan cover album, gradien tema aktif, tipografi `cosmic-text`, dan watermark `R • ustspotify`. | Tombol **Lyric Card** di panel Lirik |
| **4** | **Desktop Floating Lyrics (Always-on-Top)** | Sekali klik langsung masuk ke jendela lirik ringkas *always-on-top* yang melayang di atas browser, editor, atau game. | Tombol **Float** di panel Lirik |
| **5** | **Dual-Line Lyrics (Romanisasi Offline)** | Tampilkan romanisasi tersinkronisasi tepat di bawah lirik asli untuk lagu **Korea (Hangul)**, **Jepang (Hiragana/Katakana)**, dan **Rusia (Cyrillic)** — 100% offline tanpa limit API. | Settings → Lyrics |
| **6** | **Live Wrapped (Statistik Lokal Privat)** | Catat total jam dengar, jumlah *play*, *daily streak*, heatmap aktivitas **24 jam (UTC)**, **Top Tracks**, dan **Top Artists** secara lokal di `stats.json` (tanpa telemetri jaringan). | Settings → Live Wrapped |
| **7** | **Live Wrapped Share Card (PNG)** | Ekspor ringkasan **Live Wrapped** menjadi poster **1080×1350 PNG** estetik siap dibagikan. | Tombol **Export Wrapped PNG** di Live Wrapped |
| **8** | **1-Click Lite / Potato Mode** | Khusus laptop spek rendah: 1 tombol langsung membatasi 30 fps, mematikan blur, canvas, spectrum & animasi berat, serta memakai cover kecil — dan memulihkan pengaturan lama saat dimatikan. | Settings → Appearance |
| **9** | **Smart Focus Timer (Pomodoro + Auto-Fade)** | Timer fokus **15/3**, **25/5**, atau **50/10** yang otomatis menurunkan volume perlahan (*fade-out* 8 detik terakhir) lalu *pause* saat waktu istirahat tiba. | Settings → Smart Focus Timer |

---

## Tema & Desain yang Bisa Dipilih

Aplikasi ini mempertahankan geometri dan animasi asli Rustify (**floating rounded sidebar + collapse rail**, **top pill search bar**, **quick-pick 3×2**, **shelf horizontal**, **floating bottom player capsule**, **kurva Equalizer interaktif**, serta **animasi hover/spring**), namun dilengkapi **4 konsep tema Modern Minimal Dark** yang bisa langsung Anda pakai dan ganti kapan saja melalui *hot-reload* `custom.css` maupun pemilih skin bawaan (**Obsidian Emerald** / **Spotify Classic**).

> Buka **[`docs/design_concepts.html`](docs/design_concepts.html)** secara lokal di browser untuk mencoba preview interaktif (ganti preset, toggle rail sidebar, pindah Home/Equalizer, dan slider EQ secara langsung).

### 1. Obsidian Emerald *(Default)*
Hitam obsidian matte, border 1px tajam, aksen emerald elektrik (`#10B981`), dan ambient glow halus (`0.22`).

![Obsidian Emerald Theme Preview](docs/screenshots/themes/obsidian-emerald.png)

### 2. Carbon Indigo
Slate karbon dalam dengan glow indigo halus (`#818CF8`) dan nuansa kaca modern.

![Carbon Indigo Theme Preview](docs/screenshots/themes/carbon-indigo.png)

### 3. Graphite Cyan
Graphite dingin dengan aksen ice-cyan (`#22D3EE`) bergaya instrumen audio studio.

![Graphite Cyan Theme Preview](docs/screenshots/themes/graphite-cyan.png)

### 4. OLED Mono + Pulse
Hitam murni OLED (`#050505`), kontras putih tajam, dan aksen lime (`#D4F765`) khusus indikator aktif.

![OLED Mono + Pulse Theme Preview](docs/screenshots/themes/oled-mono.png)

### Tampilan Equalizer (6-Band Basic / Pro + Spectrum)

![Obsidian Emerald Equalizer Preview](docs/screenshots/themes/obsidian-emerald-eq.png)

---

### Perbandingan Token Warna

| Tema | `bg_top` | `bg_bottom` | `accent` | `text` | `muted` | `blur` / `tint` | File Preset |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | --- |
| **Obsidian Emerald** *(default)* | `#111514` | `#08090A` | `#10B981` | `#F4F6F5` | `#9AA5A0` | `24px` / `0.14` | [`obsidian-emerald.css`](docs/themes/obsidian-emerald.css) |
| **Carbon Indigo** | `#141826` | `#0A0C12` | `#818CF8` | `#F3F4F8` | `#9BA3B8` | `28px` / `0.18` | [`carbon-indigo.css`](docs/themes/carbon-indigo.css) |
| **Graphite Cyan** | `#101920` | `#070B0E` | `#22D3EE` | `#EFF6FA` | `#8BA3B2` | `20px` / `0.12` | [`graphite-cyan.css`](docs/themes/graphite-cyan.css) |
| **OLED Mono + Pulse** | `#121212` | `#050505` | `#D4F765` | `#FAFAFA` | `#A1A1AA` | `18px` / `0.10` | [`oled-mono.css`](docs/themes/oled-mono.css) |

---

## Cara Mengganti Tema di Aplikasi

### A. Skin Bawaan (Tanpa Edit File)
Saat pertama kali dibuka atau lewat **Settings → Appearance**, Anda dapat berpindah antara:
- **Obsidian Emerald** — tampilan Modern Minimal Dark dengan panel kaca rounded & aksen emerald.
- **Spotify** — tata letak klasik desktop yang paling ringan di GPU.

### B. Ganti Preset Warna secara Instan (`custom.css` Hot-Reload)
Cukup salin salah satu file preset dari folder [`docs/themes/`](docs/themes/) ke direktori data aplikasi Anda dengan nama **`custom.css`** — tampilan langsung berubah tanpa perlu restart:

| OS | Lokasi file `custom.css` |
| --- | --- |
| **Windows** | `%LOCALAPPDATA%\rustspotify\custom.css` |
| **Linux** | `~/.local/share/rustspotify/custom.css` |
| **macOS** | `~/Library/Application Support/rustspotify/custom.css` |

Contoh cepat di Windows PowerShell:
```powershell
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\rustspotify" | Out-Null
Copy-Item "docs\themes\carbon-indigo.css" "$env:LOCALAPPDATA\rustspotify\custom.css" -Force
```

> Variabel CSS yang didukung (`crates/rustify/src/css.rs`): `--bg-top`, `--bg-bottom`, `--bg-glow`, `--wallpaper-opacity`, `--accent`, `--text-color`, `--muted-color`, `--faint-color`, `--ink-color`, `--surface-bg`, `--surface-border`, `--button-bg`, `--button-hover-bg`, `--play-bg`, `--play-color`, `--glass-tint`, `--blur`.

---

## Build via GitHub Releases

Anda **tidak perlu** menginstal Rust atau Visual Studio Build Tools di komputer lokal.

1. **Build cepat Windows saja:**
   - Buka tab **Actions** → pilih workflow **Build Windows** ([`build-windows.yml`](.github/workflows/build-windows.yml)) → **Run workflow** (juga otomatis jalan saat ada push ke `main` pada source code).
   - Setelah selesai, unduh artifact **`RustSpotify-windows-x86_64`** (`RustSpotify-<version>-windows-x86_64.exe` portable atau `Setup.exe`).
2. **Rilis penuh (Windows, Linux, macOS):**
   - Buka tab **Actions** → pilih **Release** ([`release.yml`](.github/workflows/release.yml)) → **Run workflow**, atau push tag `v0.1.8`.

### Build dari Source (Lokal)
Membutuhkan **Rust ≥ 1.90** (diperlukan oleh `vendor/rust-glass` edition 2024) dan MSVC Build Tools / Windows SDK (atau dependensi audio/grafis Linux/macOS):

```sh
cargo build --release --workspace
cargo test --workspace
```

Untuk membuat file portable & installer Windows:
```powershell
.\scripts\package-windows.ps1
```

---

## Arsitektur Workspace

- `crates/rustify-proto` — definisi protokol GraphQL/protobuf dan endpoint.
- `crates/rustify-core` — autentikasi, katalog, lirik, canvas, DJ, local files, Discord RPC, data pengguna (`%LOCALAPPDATA%\rustspotify`), dan PlayPlay.
- `crates/rustify-audio` — decoder audio (Ogg/FLAC/lokal), output `cpal`, EQ/efek, dan spectrum.
- `crates/rustify-player` — service pemutar tunggal, queue, autoplay, prefetch, decrypt.
- `crates/rustify-cli` — CLI diagnostik.
- `crates/rustify` — UI desktop (Obsidian Emerald / Classic), settings, hot-reload CSS, tray, media keys, installer.
- `vendor/rust-glass` — framework UI GPU (*wgpu* + *winit*, edition 2024).
- `vendor/symphonia-codec-vorbis` — patch lokal `symphonia-codec-vorbis`.

---

## Perubahan dari Upstream Rustify

- Tema default diubah menjadi **Obsidian Emerald** (pengganti aksen ungu *Liquid Glass* lama) di `ui_kit.rs`, `skin.rs`, `model.rs`, `mini.rs`, `main.rs`, `setup.rs`, dan `css.rs`.
- Penamaan aplikasi, window title, `app_id`, PE metadata Windows, autostart, installer, MPRIS/tray identity, dan direktori data pengguna dipisahkan ke **`RustSpotify`** (`%LOCALAPPDATA%\rustspotify`).
- Auto-updater ke repositori upstream `Davidonchik/rustify` dimatikan (`RELEASES_API = ""` di `crates/rustify/src/updater.rs`).
- Ditambahkan 4 file preset CSS siap pakai di [`docs/themes/`](docs/themes/), preview interaktif [`docs/design_concepts.html`](docs/design_concepts.html), dan workflow [`build-windows.yml`](.github/workflows/build-windows.yml).

---

## Data & Privasi

- Data lokal, cache, dan `custom.css` disimpan terpisah dari Rustify asli:
  - **Windows:** `%LOCALAPPDATA%\rustspotify`
  - **Linux:** `~/.local/share/rustspotify`
  - **macOS:** `~/Library/Application Support/rustspotify`
- Token, kunci, dan `session.json` tidak pernah di-commit ke repositori.

---

## Lisensi & Atribusi

Proyek ini dibangun di atas **[Rustify](https://github.com/Davidonchik/rustify)** dan tetap mempertahankan seluruh pemberitahuan lisensi wajib:

- **Kode utama:** [MIT License](LICENSE) (`Copyright (c) 2026 Rustify contributors`).
- **Framework UI `vendor/rust-glass`:** `MIT OR Apache-2.0` ([LICENSE-MIT](vendor/rust-glass/LICENSE-MIT), [LICENSE-APACHE](vendor/rust-glass/LICENSE-APACHE)), berbasis [MasterKPG/rust-glass](https://github.com/MasterKPG/rust-glass).
- **Resource PlayPlay pihak ketiga:** `crates/rustify-core/src/playplay/data/` berasal dari [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless) dengan lisensi **CC BY-NC-SA 4.0** (non-komersial dan *share-alike*). Lihat [NOTICE.md](crates/rustify-core/src/playplay/data/NOTICE.md) untuk detail lengkap.
