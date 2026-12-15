# Kebutuhan produk

Pricing for Your Business adalah aplikasi open source untuk membantu satu usaha kuliner mengelola harga dan performa menu. Setiap instalasi melayani satu usaha.

## Cakupan versi pertama

| ID | Kebutuhan | Status |
| --- | --- | --- |
| REQ-001 | Login nama pengguna, sesi admin dan logout | Diterapkan; tes SQLite, pengujian MySQL dan browser belum dilakukan |
| REQ-002 | Kategori, menu, bahan dan perhitungan HPP | Parsial: kategori serta tambah, ubah, arsip, pulihkan, pencarian dan paginasi menu tersedia; bahan, resep dan HPP dasar tersedia; impor dan integrasi fitur lanjutan belum tersedia |
| REQ-003 | Harga jual, target margin dan harga pasar | Parsial: ringkasan margin dan harga pasar tersedia; pengelolaan harga terintegrasi dan pemeriksaan paritas belum selesai |
| REQ-004 | Penjualan, impor dan analisis performa | Parsial: pencatatan, koreksi dan analisis dasar tersedia; input massal, impor dan regresi menyeluruh belum selesai |
| REQ-005 | Kriteria, perhitungan SAW dan rekomendasi harga | Parsial: kriteria, perhitungan, riwayat dan penerapan rekomendasi dasar tersedia; regresi menyeluruh belum selesai |
| REQ-006 | Bundling dan promosi | Direncanakan |
| REQ-007 | Dashboard dan ekspor CSV | Direncanakan |

Aplikasi memakai identitas sendiri dan antarmuka sederhana yang dirender server. Data dimulai dari database baru; migrasi data aplikasi lain tidak termasuk cakupan. Lihat [tahapan](Task.md).
