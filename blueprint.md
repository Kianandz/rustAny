# 🛠️ Blueprint Pengembangan: rustAny
**Universal Native Rust App Crafter & Bundler**

> **Catatan Penggunaan:** Centang kotak `[ ]` menjadi `[x]` setiap kali sebuah langkah atau fitur selesai dikerjakan. Simpan file ini dan kirimkan kembali kapan saja untuk melanjutkan pengembangan dari titik terakhir.

---

## 📌 1. Visi & Spesifikasi Utama
- **Nama Aplikasi:** `rustAny`
- **Core Stack:** Rust (100% Core Engine + Cross-Platform UI).
  - *Rekomendasi UI Framework:* **Iced** atau **egui** (Pure Rust, ringan, native, tanpa ketergantungan WebView) atau **Tauri v2** (jika ingin diagram visual interaktif yang lebih kaya dengan HTML/JS). *Kita akan putuskan di Fase 1.*
- **Target Platform `rustAny` (Host App):**
  - Windows 10 - terbaru (`.exe` / `.msi`)
  - Linux: Debian/Ubuntu (`.deb`), Arch (`.pkg.tar.zst`), Universal (`.AppImage`)
  - Android (`.apk` / `.aab`) - *penyesuaian kontrol sentuh*
- **Target Output (Apps yang di-craft oleh user):**
  - Web Bundle, Windows `.exe`, Linux (`.deb`, `.AppImage`, Arch), Android `.apk`.
- **Fitur Utama:**
  - Input fleksibel (single file, multi-file, atau upload folder).
  - Auto-detection & auto-generate struktur proyek (Default Template vs Custom Structure).
  - Visualisasi Diagram/Tree Folder yang bisa dikustomisasi oleh user.
  - Built-in Code Injector (user/developer bebas menambah atau mengedit kode sebelum di-build).
  - Mode Ramah Pemula (Wizard/GUI) & Mode Advanced (Full Config & Flags).

---

## 🏗️ 2. Arsitektur Proyek (Modular Workspace)
Agar mudah dirawat dan cross-platform, repositori akan menggunakan **Cargo Workspace**:
```text
rustAny/
├── Cargo.toml                 # Workspace root
├── .github/workflows/         # CI/CD (Auto-build Win, Linux, Android)
├── crates/
│   ├── rustany-core/          # Logic inti: analyzer, bundler, file IO, templates
│   ├── rustany-builder/       # Wrapper compiler (rustc, cargo, NDK, appimagetool, dll.)
│   ├── rustany-diagram/       # Parser & generator struktur folder/diagram
│   └── rustany-ui/            # Antarmuka grafis (GUI)
├── templates/                 # Default struktur folder untuk tiap jenis output
└── docs/                      # Dokumentasi & Blueprint
```

---

## 🚦 3. Roadmap & Checklist Pengembangan

### Fase 0: Setup Environment, GitHub & VS Code
- [ ] Buat repositori GitHub baru bernama `rustAny` (set `.gitignore` untuk Rust).
- [x] Inisialisasi struktur Cargo Workspace di root proyek.
- [ ] Clone repositori ke komputer lokal.
- [ ] Install toolchain Rust terbaru via `rustup` (`rustc`, `cargo`, `rustfmt`, `clippy`).
- [ ] Setup VS Code dengan ekstensi wajib:
  - [ ] `rust-analyzer`
  - [ ] `Even Better TOML`
  - [ ] `CodeLLDB` (untuk debugging)
  - [ ] `Error Lens`
- [ ] Inisialisasi struktur Cargo Workspace di root proyek.
- [ ] Buat branch strategy (`main` untuk rilis stabil, `dev` untuk pengembangan).

- [x] Tentukan pilihan UI Framework (`egui`/`iced` untuk pure Rust vs `Tauri v2`). -> *egui*
- [x] Buat modul **Input Scanner**: mendeteksi jenis file/folder yang di-upload user.
- [x] Buat sistem **Default Template Manager**:
  - [x] Template struktur Web -> Native Wrapper.
  - [x] Template struktur Rust Pure App.
  - [x] Template struktur Custom.
- [x] Implementasi **Config Schema** (`rustany.toml` atau `rustany.json`).

### Fase 1: Fondasi `rustany-core` (Smart Analyzer & Template Engine)
- [ ] Tentukan pilihan UI Framework (`egui`/`iced` untuk pure Rust vs `Tauri v2`).
- [ ] Buat modul **Input Scanner**: mendeteksi jenis file/folder yang di-upload user (Web HTML/JS/CSS, Rust source, Python/Node, aset gambar, dll.).
- [ ] Buat sistem **Default Template Manager**:
  - [ ] Template struktur Web -> Native Wrapper.
  - [ ] Template struktur Rust Pure App.
  - [ ] Template struktur Custom.
- [x] Buat parser yang mengubah direktori upload menjadi representasi *Tree Data Structure*.
- [x] Generator diagram visual (ASCII tree / Node graph) agar pemula paham isi aplikasi mereka.

- [ ] Implementasi **Config Schema** (`rustany.toml` atau `rustany.json`) untuk menyimpan detail input, output, metadata app (nama, ikon, versi, izin).

### Fase 2: `rustany-diagram` (Struktur Folder & Kustomisasi)
- [ ] Buat parser yang mengubah direktori upload menjadi representasi *Tree Data Structure*.
- [ ] Fitur **Auto-Structuring**: otomatis menata ulang file jika user upload banyak file/folder sekaligus.
- [ ] Fitur **Custom Structuring**: user bisa memindahkan, menambah, atau menghapus node folder di diagram sebelum proses *craft*.
- [x] **Windows Output (`.exe`):** Support build `x86_64-pc-windows-msvc` / `gnu`.
- [x] **Web Output:** Bundling WASM atau static web asset optimizer.

- [ ] Generator diagram visual (ASCII tree / Node graph) agar pemula paham isi aplikasi mereka.

### Fase 3: `rustany-builder` (Cross-Platform Crafting Engine)
- [ ] Integrasi target toolchain installer (pengecekan otomatis apakah target compiler tersedia di mesin user).
- [ ] **Windows Output (`.exe`):** Support build `x86_64-pc-windows-msvc` / `gnu` (Win 10+).
- [ ] **Linux Outputs:**
  - [ ] Generator `.deb` (integrasi dengan `cargo-deb` logic).
- [x] **Halaman Home / Dashboard:** Pilihan cepat "New Project" atau "Open Existing".

  - [ ] Generator `.AppImage` (bundling aset & AppRun).
  - [ ] Generator paket Arch Linux (`PKGBUILD` / `.pkg.tar.zst`).
- [ ] **Android Output (`.apk`):** Integrasi wrapper Android NDK / `cargo-ndk` / `cargo-apk`.
- [ ] **Web Output:** Bundling WASM atau static web asset optimizer.
- [ ] Implementasi sistem log real-time agar user bisa melihat proses build tanpa bingung.

### Fase 4: `rustany-ui` (Antarmuka Ramah Pemula & Advanced Mode)
- [ ] **Halaman Home / Dashboard:** Pilihan cepat "New Project" atau "Open Existing".
- [ ] **Drag & Drop Zone:** Area upload file/folder yang intuitif.
- [ ] **Output Selector:** Pilihan format output dengan penjelasan detail (ukuran estimasi, syarat OS, dll.).
- [ ] **Visual Structure Editor:** Tampilan tree/diagram interaktif (Default vs Custom).
- [ ] **Code Editor / Injector Panel:** Tempat user/developer menambahkan custom code sebelum compile.
- [ ] **Toggle Mode:** Switch antara *Beginner Mode* (sederhana & terpandu) dan *Advanced Mode* (flag compiler, env vars, detail output).
- [ ] **Progress & Error Helper:** Pesan error yang diterjemahkan ke bahasa manusia agar pemula tidak panik.

### Fase 5: Testing, Packaging `rustAny` & Rilis (CI/CD)
- **Pilihan UI Framework:** `egui` (Pure Rust, eframe).
- **Target OS Prioritas Pertama untuk Development:** Windows 10/11.

- [ ] Tulis unit test untuk `rustany-core` dan `rustany-diagram`.
- [ ] Setup **GitHub Actions** (`.github/workflows/release.yml`) untuk auto-compile `rustAny`:
  - [ ] Build `.exe` untuk Windows 10+.
  - [ ] Build `.deb`, `.AppImage`, dan Arch package untuk Linux.
  - [ ] Build `.apk` untuk Android.
- [ ] Buat halaman dokumentasi singkat (`README.md`) dengan panduan instalasi dan penggunaan.
- [ ] Rilis versi pertama (`v0.1.0-alpha`) di GitHub Releases.

---

## 📝 4. Log Keputusan & Catatan Teknis
*(Isi bagian ini seiring berjalannya proyek agar konteks tidak hilang)*
- **Pilihan UI Framework:** *(Belum ditentukan — Pure Rust `egui`/`iced` vs `Tauri v2`)*
- **Target OS Prioritas Pertama untuk Development:** *(Contoh: Windows 10/11 atau Linux)*