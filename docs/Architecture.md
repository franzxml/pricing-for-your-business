# Arsitektur

## Kondisi saat ini

Fondasi Laravel Rust 0.3 beta dibuat dari aplikasi awal resmi. Rust edition 2024 dan minimum 1.99 tercantum di `Cargo.toml`; `Cargo.lock` menyimpan dependency terkunci. SQLite dan MySQL diaktifkan sebagai driver. Halaman awal dirender server memakai MiniJinja. Login nama pengguna, sesi, logout, pembuatan admin, dan alur domain utama tersedia sebagai prototipe; kesesuaian lengkap dengan kebutuhan dan kesiapan operasional masih perlu diverifikasi.

## Arah implementasi

Satu instalasi melayani satu usaha. SQLite untuk pengembangan dan MySQL 8 untuk produksi. Pengujian saat ini mencakup keduanya dalam database terisolasi. Formulir login diproses server dengan sesi dan token CSRF. Admin dibuat secara interaktif dengan `admin:create`; seeder bawaan tidak membuat kredensial. Perhitungan harga, penjualan, dan SAW memerlukan pengujian nilai historis dan kasus tidak lengkap. Laravel Rust masih beta dan bisa berubah sebelum 1.0.

## Struktur

`src/` memuat routes, handlers, konfigurasi, dan model; `database/` memuat migrasi; `resources/` memuat tampilan; `tests/` memuat pengujian. `docs/` berisi keputusan dan laporan.

[Dokumentasi Laravel Rust 0.x](https://laravel.com/rust/docs/installation) · [Database](https://laravel.com/rust/docs/database) · [Views](https://laravel.com/rust/docs/views)

## Kategori dan menu

Nama kategori dinormalisasi dengan menyatukan spasi dan membandingkan huruf kecil. Hash SHA-256 dari nilai hasil normalisasi menjadi kunci unik, termasuk untuk permintaan bersamaan. Menu menyimpan kategori, harga jual, target margin dan waktu pengarsipan; nominal memakai `Decimal`. Tampilan menyediakan penambahan, pengubahan, pengarsipan, pemulihan, pencarian, filter kategori dan paginasi. Perubahan harga dicatat secara atomik bersama pengguna. Bahan, komposisi dan impor CSV menu sudah tersedia. TODO: verifikasi pembulatan masukan dengan lebih dari dua desimal antara SQLite dan MySQL sebelum menyatakan paritas.

## Bahan dan HPP

Bahan dapat ditambah, diubah, dicari, difilter dan dihapus jika tidak dipakai dalam komposisi. Komposisi menu menyimpan jumlah per bahan, mencegah bahan ganda, dan menghitung HPP per porsi dari jumlah serta harga satuan terkini, dibulatkan dua desimal. Tanpa komposisi, HPP tidak tersedia. Impor CSV bahan tersedia; pemeriksaan visual dan aksesibilitas menyeluruh masih diperlukan.

## Harga dan pasar

Layanan harga menghitung HPP terkini, margin aktual dari harga tersimpan dan harga berdasarkan target; HPP tanpa komposisi serta margin untuk harga nol tidak tersedia. Observasi harga pasar dapat ditambah, diubah dan dihapus. Rata-rata dihitung dari seluruh observasi menu aktif. Layar harga masih sederhana; harga dan target diubah melalui formulir menu.

## Penjualan dan performa awal

Data penjualan disimpan per menu dan tanggal beserta snapshot harga jual dan HPP saat pencatatan. Koreksi tanggal, jumlah atau catatan mempertahankan snapshot; penggantian menu mengambil nilai menu baru. Jika koreksi bertemu baris tujuan yang sudah ada, nilai dan snapshot baris tujuan dipertahankan. Riwayat jumlah dicatat ketika berubah. Analisis periode memakai jumlah terjual periode serta harga dan HPP terkini. Input massal, impor CSV/XLSX dan dashboard berbasis snapshot tersedia.

## Kriteria, SAW dan rekomendasi awal

Kriteria memakai bobot 1–5. Perhitungan membaca data saat permintaan, menilai minimal dua menu dengan HPP dan harga lengkap, menyimpan skor dan kontribusi kriteria serta snapshot harga/HPP, dan memakai kembali hasil terakhir jika matriks hasil tidak berubah. Kriteria yang digunakan riwayat tidak dapat dihapus. Rekomendasi dihitung server, tidak menerima harga manual, dan penerapannya mengubah harga serta mencatat riwayat dalam transaksi. Cakupan paritas dan keamanan konkurensi masih perlu verifikasi.

## Impor, dashboard, paket dan promosi

Impor bahan dan menu menerima CSV; impor penjualan menerima CSV atau XLSX. Ukuran maksimum 2 MB dan 1.000 baris; XLSX juga dibatasi jumlah entri dan ukuran hasil dekompresi. Tanggal penjualan yang sudah memiliki data dilewati. Dashboard menyediakan filter periode dan ekspor CSV dengan BOM serta pengamanan formula. Bundling dan promosi menyimpan snapshot harga/HPP dan menyediakan perhitungan dari target margin. Batasan dan skenario pengujian tercatat di [Report](Report.md).
