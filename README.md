# Pricing for Your Business

Aplikasi open source untuk membantu usaha kuliner mengelola harga, biaya, dan performa menu. Satu instalasi ditujukan untuk satu usaha.

## Status

Prototipe Laravel Rust mencakup pengelolaan menu dan bahan, HPP, harga pasar, penjualan, SAW, rekomendasi, bundling, promosi, dashboard, dan impor/ekspor. Kesesuaian seluruh aturan dan pengujian menyeluruh masih berlangsung; aplikasi belum siap untuk operasional. Lihat [rencana tugas](docs/Task.md) dan [hasil pemeriksaan](docs/Report.md).

## Pengembangan

Laravel Rust masih beta dan memerlukan Rust 1.99 atau lebih baru. [Petunjuk resmi](https://laravel.com/rust/docs/installation). Konfigurasi contoh menggunakan SQLite; MySQL 8 adalah target produksi. Untuk instalasi lokal baru:

```sh
cp .env.example .env
mkdir -p storage/app
cargo run --locked -- key:generate
cargo run --locked -- migrate --force
cargo run --locked -- admin:create
cargo run --locked
```

Masukkan nama pengguna dan kata sandi admin secara interaktif; tidak ada kredensial bawaan. Buka `http://localhost:8000`. Perintah kunci dan migrasi diperiksa pada direktori SQLite baru; alur browser diperiksa dengan data sintetis. Sebelum produksi, tetapkan konfigurasi aman dan tinjau [keamanan](docs/Security.md). Jalankan `cargo test --locked -- --test-threads=1` untuk tes lokal. Untuk MySQL, lihat [pengujian](docs/Quality.md); jangan gunakan database yang berisi data.

## Dokumentasi

[Panduan kontribusi](AGENTS.md) · [Kebutuhan](docs/PRD.md) · [Arsitektur](docs/Architecture.md) · [Pengujian](docs/Quality.md)

## Lisensi dan atribusi

Dikembangkan oleh [franzxml](https://github.com/franzxml). Kode tersedia dengan [lisensi MIT](LICENSE).
