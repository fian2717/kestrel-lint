# kestrel-lint

`kestrel-lint` adalah *static policy linter* berbasis CLI yang ditulis dalam Rust untuk memvalidasi manifes YAML Kubernetes secara cepat dan *fail-closed*—tanpa memerlukan koneksi ke cluster aktif.

Dirancang dengan pendekatan diagnostik yang jelas dan deterministik, `kestrel-lint` membantu tim platform, DevOps, dan pengembang menangkap konfigurasi *workload* berisiko sejak tahap pengembangan lokal maupun *pull request* CI/CD.

---

## Fitur Utama

* **Eksekusi Lokal & Cepat:** Memeriksa manifes YAML langsung di mesin lokal atau runner CI tanpa ketergantungan jaringan maupun API server Kubernetes.
* **Pendekatan *Fail-Closed*:** Pelanggaran aturan berstatus `ERROR` mengembalikan *exit code* non-zero (`1`), dan flag `--strict` memungkinkan peringatan (`WARN`) memblokir pipeline CI.
* **Diagnostik Terstruktur:** Menampilkan ID aturan (`KST001`, `KST002`), tingkat keparahan, jalur berkas, dan pesan masalah yang mudah dipindai.
* **Siap untuk CI/CD:** Terintegrasi dengan alur kerja standar Rust (`cargo test`, `cargo clippy`, `cargo fmt`).

---

## Instalasi

### Prasyarat

* Rust toolchain (`rustc` dan `cargo`, edisi 2021 / *stable* terbaru)
* Git

### Build dari Sumber

```bash
git clone [https://github.com/fian2717/kestrel-lint.git](https://github.com/fian2717/kestrel-lint.git)
cd kestrel-lint
cargo build --release
