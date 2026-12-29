# 🦀 rustAny

**Universal Native Rust App Crafter & Bundler**

`rustAny` adalah tool universal berbasis 100% bahasa pemrograman Rust untuk mendeteksi, menstrukturkan, dan meng-craft (compile & bundle) berbagai jenis proyek (Web, Python, Node.js, atau Pure Rust) menjadi aplikasi *native* lintas platform yang ringan dan cepat tanpa ketergantungan WebView yang berat.

---

## 🏗️ Struktur Workspace

Repositori ini menggunakan Cargo Workspace:
- `rustany-core`: Logika inti (Smart Scanner, Config Schema, Template Engine).
- `rustany-diagram`: Parser struktur folder & generator visual tree.
- `rustany-builder`: Wrapper compiler lintas platform (`cargo`, `rustc`, dll.).
- `rustany-ui`: Antarmuka grafis modern berbasis `egui` (`eframe`).

---

## 🚀 Memulai (Getting Started)

1. Pastikan Anda telah menginstal toolchain Rust (`cargo`, `rustc` via [rustup](https://rustup.rs/)).
2. Clone repositori ini:
   ```bash
   git clone https://github.com/Kianandz/rustAny.git
   cd rustAny
   ```
3. Jalankan aplikasi GUI:
   ```bash
   cargo run -p rustany-ui
   ```

---

## 📄 Lisensi
[MIT License](LICENSE)
