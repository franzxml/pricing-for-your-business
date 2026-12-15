# Laporan Progres: Pricing for Your Business

Sumber spesifikasi dan ID tugas: [Task.md](Task.md).

## Ringkasan status

| ID | Tugas | Status | Pembaruan terakhir | Langkah berikutnya |
| --- | --- | --- | --- | --- |
| [TASK-001](Task.md#task-001) | Adopsi 12 template PAL | Selesai | 2026-12-15 WIB | Tetapkan cakupan produk di PRD saat sudah disepakati |

## Catatan pengerjaan

### 2026-12-15 | TASK-001

- Yang dikerjakan: Terapkan 12 template dan sesuaikan navigasi serta pohon direktori.
- Verifikasi: Inventaris 12 Markdown dan tautan lokal beserta anchor diperiksa. Tes aplikasi dan CI tidak berlaku pada perubahan ini.
- Batas: Kode, dependensi, workflow, commit, dan push tidak dibuat.

### 2026-12-16 | TASK-002 — Fondasi awal

- Rust 1.100.1 dan Laravel Rust 0.3.0 beta digunakan untuk menyusun fondasi. Driver SQLite dan MySQL diaktifkan; halaman awal memakai template server.
- `cargo test --locked`: dua tes bawaan lulus menggunakan SQLite in-memory. Percobaan awal gagal karena koneksi default belum dikonfigurasi; konfigurasi pengujian telah diperbaiki dan suite diulang.
- `cargo fmt --all --check` lulus. Pemeriksaan nama sumber tidak menemukan identitas proyek lain pada berkas yang dicari.
- Login, fitur bisnis, validasi komprehensif, build frontend, pengujian MySQL 8 dan pemeriksaan end-to-end belum dilakukan. Docker daemon tidak tersedia; MySQL host yang teramati adalah 9.6.0, bukan 8.
- Belum ada commit atau push. Sumber Git awal berupa berkas belum terlacak; periksa cakupan publik dan izin commit sebelum publikasi.

### 2026-12-16 | TASK-002 — Login

- Ditambahkan login nama pengguna dan kata sandi, proteksi dashboard, logout, dan pembuatan admin interaktif tanpa kredensial tetap di seeder. Konfigurasi contoh menetapkan cookie sesi browser dan batas tidak aktif 120 menit.
- `cargo test --locked`: enam tes lulus pada SQLite in-memory, termasuk pembuatan admin, login/logout, penolakan sandi salah, akses tamu, atribut cookie sesi, dan tes API scaffold. Percobaan awal tes cookie membaca header cookie yang salah; tes diperbaiki untuk memeriksa cookie sesi bernama. CSRF lintas origin, perilaku browser, dan MySQL 8 belum diuji.
- Fitur domain, pengujian menyeluruh, commit dan push tetap belum selesai.

### 2026-12-16 | TASK-002 — Kategori dan menu awal

- Tambah kategori dengan normalisasi spasi dan huruf; kunci unik hash mencegah duplikasi bersamaan. Menu dapat ditambahkan, diarsipkan dan dipulihkan; nominal desimal disimpan bersama target margin. Ubah, riwayat harga, komposisi, impor, pencarian dan paginasi belum tersedia.
- `cargo test --locked` lulus 11 tes pada SQLite in-memory dan MySQL 8.4.13 terisolasi. Server MySQL uji dihentikan setelah pemeriksaan. Uji belum mencakup browser maupun integrasi seluruh fitur.
- Perubahan masih belum di-commit atau di-push. Fitur bisnis lain belum selesai.

### 2026-12-16 | TASK-002 — Ubah menu dan filter

- Ditambahkan ubah menu dan riwayat harga yang ditulis atomik, pencarian, filter kategori, tab arsip, pilihan jumlah baris, dan paginasi. Komposisi bahan dan impor menu belum tersedia.
- Tes terpilih SQLite dan 13 tes MySQL 8.4.13 terisolasi lulus; instance MySQL uji dihentikan dan direktori sementaranya dihapus. Tes memakai akun dan data sintetis. Belum ada pengujian browser.
- TODO: verifikasi pembulatan nilai lebih dari dua desimal dan kesesuaiannya pada kedua database. Hasil aplikasi belum mencakup semua kebutuhan; belum ada commit atau push.

### 2026-12-16 | TASK-002 — Bahan dan HPP dasar

- Ditambahkan pengelolaan bahan, perlindungan hapus bahan yang dipakai menu, serta komposisi dengan hitung HPP dari harga satuan terkini.
- Suite 17 tes lulus pada SQLite in-memory dan MySQL 8.4.13 terisolasi. Tambahan pemeriksaan perubahan harga bahan terhadap HPP lulus pada SQLite; belum diulang di MySQL. Server MySQL uji sementara dihentikan.
- TODO: impor bahan/menu, integrasi HPP ke margin dan fitur lanjutan, pembulatan lintas database, pemeriksaan browser dan seluruh kebutuhan lain. Belum ada commit/push.

### 2026-12-16 | TASK-002 — Harga dan pasar dasar

- Ditambahkan layanan perhitungan HPP, margin dan harga berdasarkan target serta pengelolaan dan rata-rata harga pasar. Integrasi penyuntingan harga dan fitur lanjutan masih belum lengkap.
- Suite 22 tes lulus di MySQL 8.4.13 terisolasi; server dan direktori database uji sementara telah dihentikan dan dibersihkan. Pemeriksaan browser belum dilakukan.
- TODO: impor data, integrasi fitur penjualan, SAW, rekomendasi, bundling, promosi dan dashboard, serta pembulatan masukan lebih dari dua desimal. Belum ada commit/push.

### 2026-12-16 | TASK-002 — Penjualan dan performa awal

- Ditambahkan pencatatan, koreksi, hapus, snapshot harga/HPP dan riwayat jumlah, termasuk penggabungan dan penggantian menu; analisis periode memakai harga dan HPP terkini. Input massal, impor dan dashboard belum selesai.
- Suite 25 tes lulus pada MySQL 8.4.13 terisolasi sebelum penambahan tes penggantian menu dan analisis performa. Tes penggantian menu dan dua tes performa lulus pada SQLite; perlu diuji ulang pada MySQL.
- TODO: uji integrasi lanjutan, impor, SAW, rekomendasi, bundling, promosi, dashboard dan browser. Belum ada commit/push.

### 2026-12-16 | TASK-002 — Kriteria dan SAW awal

- Ditambahkan pengelolaan kriteria, penilaian SAW dan snapshot, serta penyimpanan dan penerapan rekomendasi tanpa input harga manual. Tes terpilih lulus pada SQLite.
- Suite MySQL awal gagal karena tes mengasumsikan ID selalu dimulai dari 1; tes telah diperbaiki menggunakan ID aktual dan lulus pada SQLite. Pengujian ulang MySQL menyeluruh masih diperlukan.
- Kompatibilitas seluruh skenario SAW, impor, bundling, promosi, dashboard dan browser masih belum lengkap. Belum ada commit/push.

### 2026-12-16 | TASK-002 — Prototipe dan validasi

- Implementasi berkembang mencakup impor bahan/menu CSV, impor penjualan CSV/XLSX, input massal penjualan, dashboard dan ekspor CSV, bundling serta promosi.
- `cargo fmt -- --check` berhasil. Suite 42 tes lulus pada SQLite in-memory dan MySQL 8.4.13 dengan database sementara; server MySQL dihentikan dan data dibersihkan. Pengujian menggunakan data sintetis.
- Pada SQLite baru, pembuatan kunci dan 14 migrasi berhasil. Browser memverifikasi login dan pembuatan kategori, menu, bahan dan komposisi; HPP hasil contoh sesuai. Pemeriksaan ini tidak mencakup seluruh alur, perangkat seluler, keamanan menyeluruh, atau deployment.
- TODO: verifikasi semua aturan dan kasus SAW serta impor terhadap kebutuhan, pembulatan input lebih dari dua desimal pada kedua database, konkurensi, dan pengalaman aksesibilitas. Aplikasi belum dinyatakan siap operasional.
- AGENTS.md Maintenance Check: status, setup dan bukti stack diperbarui sesuai implementasi; dokumen terkait diselaraskan. Git Compliance Check: peninjauan file, identitas, remote dan target dilakukan sebelum commit/push yang diminta pengguna.

- `cargo clippy --locked --all-targets -- -D warnings` belum berjalan karena komponen Clippy tidak terpasang. Build frontend dan pemeriksaan otomatis aksesibilitas belum dijalankan.

### 2026-12-16 | TASK-003 — Deskripsi repositori dan README

- README diterjemahkan ke bahasa Inggris dengan mempertahankan status prototipe, petunjuk setup, lisensi MIT, dan atribusi pengembang. Deskripsi GitHub diatur dalam bahasa Inggris.
- Verifikasi: tinjau perubahan Markdown, tautan lokal, deskripsi repositori dan status Git. Perubahan tidak mengubah kode aplikasi; tes aplikasi tidak diperlukan.
- AGENTS.md Maintenance Check: tidak ada perubahan stack atau alur yang memerlukan pembaruan panduan. Git Compliance Check: commit dan push ke `main` diminta pengguna; tinjau identitas dan remote sebelum mengirim.
