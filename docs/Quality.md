# Quality: Pricing for Your Business

Status penerapan: tes lokal tersedia; workflow CI dan aturan merge belum diverifikasi. Bukti dan batas pengujian ada di [Report](Report.md).

## Metode pengujian E2E

- **Target:** [Alur kritis dan risiko yang dicakup]. Tautkan ID kebutuhan atau kriteria penerimaan dari PRD atau Task. Pilih jalur sukses utama, kegagalan yang penting, dan regresi terdampak.
- **Perangkat uji:** [Runner, versi, path konfigurasi, browser/viewport atau klien yang diuji, dan tautan panduan resmi sesuai versi]. Cantumkan perintah setup, start, dan E2E yang sama untuk lokal dan CI.
- **Lingkungan:** Gunakan build, akun, database, dan data sintetis khusus uji. Siapkan fixture yang deterministik, tunggu aplikasi siap sebelum menjalankan tes, dan pisahkan data tiap tes. Jangan gunakan kredensial atau data production.
- **Cara menguji:** Jalankan alur dari antarmuka pengguna atau klien publik. Periksa hasil yang benar-benar bisa diamati, termasuk keadaan setelah dimuat ulang jika relevan. Untuk UI web, utamakan locator berbasis peran atau label dan tunggu kondisi yang diharapkan, bukan jeda tetap. Catat integrasi yang memakai adapter uji; jangan anggap hasil itu sebagai pengujian layanan asli.
- **Bukti:** Simpan ringkasan hasil dan, bila gagal, log, screenshot, atau trace yang sudah dipastikan tidak memuat data sensitif. Catat kegagalan intermiten walaupun retry berhasil; jangan menganggap retry sebagai perbaikan.

## Matriks skenario

| ID / acuan | Alur dan prasyarat | Langkah dan hasil yang diharapkan | Tes / konfigurasi | Wajib? |
| --- | --- | --- | --- | --- |
| E2E-001 / [ID kebutuhan] | [Satu alur kritis, akun, dan fixture] | [Tindakan pengguna; perubahan yang dapat diamati] | [Path spec dan browser/klien] | Ya |
| E2E-002 / [ID kebutuhan] | [Kondisi gagal atau regresi] | [Umpan balik aman; data tetap konsisten] | [Path spec dan browser/klien] | Ya |

## Quality gate sebelum merge

| Pemeriksaan | Perintah yang sudah diverifikasi | Kriteria lulus |
| --- | --- | --- |
| Format, lint, dan tipe jika berlaku | [Perintah dari repositori] | Semua pemeriksaan wajib berhasil |
| Unit/integrasi dan build jika berlaku | [Perintah dari repositori] | Tes dan build wajib berhasil |
| E2E wajib | [Perintah, suite, dan target] | Semua skenario wajib dijalankan dan berhasil pada commit yang diperiksa |

Status check yang diwajibkan: **[nama check persis seperti yang muncul di GitHub, misalnya Quality Gate]**. Gate harus gagal jika pemeriksaan wajib gagal, dibatalkan, atau dilewati tanpa alasan yang sudah disetujui. Tandai pemeriksaan yang tidak relevan secara eksplisit, berikut alasannya. Jangan menonaktifkan pemeriksaan hanya untuk meloloskan PR.

### Kebijakan retry

Default: tes wajib harus lulus pada percobaan pertama dalam run yang dipakai sebagai bukti. Jika tes gagal lalu lulus pada retry, catat sebagai intermiten dan buat gate tetap gagal. Jangan menghapus atau memindahkan tes wajib untuk meloloskan PR. Jika proyek menyetujui pengecualian, catat skenario, alasan, pihak yang menyetujui, batas waktu, dan pemeriksaan pengganti; sesuaikan aturan CI sebelum mengandalkan pengecualian tersebut.

## Rancangan GitHub Actions

1. Buat atau perbarui `.github/workflows/quality.yml` di repositori proyek. Jalankan pada `pull_request` ke cabang yang dilindungi, dan tambahkan `merge_group` jika repo memakai merge queue. Hindari filter yang membuat workflow wajib tidak berjalan.
2. Gunakan runner dan versi runtime proyek. Instal dependensi sesuai lockfile. Jalankan pemeriksaan statis, unit/integrasi, build, kemudian E2E. Untuk E2E, siapkan layanan uji, migrasi dan fixture yang diperlukan, serta cek kesiapan aplikasi.
3. Jika pemeriksaan dipisah ke beberapa job, tambahkan job ringkasan dengan nama tetap, menggunakan `needs` dan `if: always()`. Evaluasi hasil setiap job wajib dan ringkasan tes secara eksplisit; job kosong, tes wajib yang dilewati, atau hasil yang melanggar kebijakan retry tidak boleh otomatis membuat gate lulus. Gunakan izin minimum dan jangan berikan secret production ke job pengujian.
4. Setelah check muncul lewat PR uji, jadikan nama check yang benar sebagai required status check di aturan cabang. Verifikasi PR uji yang lulus bisa diteruskan dan kegagalan yang disengaja memblokir merge. Pulihkan perubahan uji dan simpan tautan run sebagai bukti.
5. Serahkan hasil ke Report: commit, tautan run, jumlah lulus/gagal/dilewati, kegagalan intermiten, dan pemeriksaan yang belum dilakukan. Jangan samakan hasil lokal dengan CI atau klaim deployment.

Referensi: [Sintaks workflow GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax) dan [Pemeriksaan wajib yang tidak berjalan atau dilewati](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

## TASK-002 — Rencana validasi

Uji aturan perhitungan, validasi input, login dan sesi, impor, riwayat penjualan, SAW serta kasus tidak lengkap. Gunakan database SQLite terisolasi dan periksa migrasi serta alur penting pada MySQL 8 terpisah. Rekam hasil aktual di [Report](Report.md). Belum ada quality gate aktif yang diverifikasi.

### REQ-001 — Hasil uji otomatis

`tests/authentication.rs` memeriksa pembuatan admin, login, sandi salah dan logout; `tests/welcome.rs` memeriksa akses tamu. Uji menggunakan SQLite in-memory. Atribut cookie sesi tamu dan login juga diuji. Login lewat browser dan tes pada MySQL 8 telah diperiksa; pengujian CSRF browser lintas origin masih diperlukan.

### REQ-002 — Hasil uji otomatis awal

`tests/categories.rs` memeriksa akses tamu, normalisasi, duplikasi dan validasi; `tests/menus.rs` memeriksa penambahan, arsip, pemulihan dan validasi harga/margin. Dua belas tes awal lulus pada SQLite in-memory dan MySQL 8.4.13 terisolasi; tes pencarian dan paginasi terbaru juga lulus pada MySQL dan SQLite sebagai tes terpilih. Pengujian MySQL memakai `PRICING_TEST_DATABASE_URL` dan `cargo test --locked -- --test-threads=1`. **Hanya gunakan database uji khusus yang boleh dikosongkan**: pengujian menjalankan migrasi dan reset. Jangan arahkan ke database yang sudah berisi data.

### REQ-002 — Bahan dan komposisi

`tests/ingredients.rs` memeriksa operasi bahan, pencarian, penolakan data dan perlindungan hapus. `tests/recipes.rs` memeriksa HPP, perubahan jumlah dan harga, penolakan duplikat serta jumlah nol. Gunakan database uji terisolasi.

### REQ-003 — Harga dan pasar

`tests/pricing.rs` memeriksa margin, nilai kosong/nol dan harga berdasarkan target. `tests/market.rs` memeriksa pengelolaan data, validasi, rata-rata dan pengecualian menu yang diarsipkan.

### REQ-004 — Penjualan

`tests/sales.rs` memeriksa snapshot, koreksi, penggantian dan penggabungan serta validasi. `tests/performance.rs` memeriksa klasifikasi dan filter periode. Tes impor tersedia; pengujian alur browser lengkap masih diperlukan.

### REQ-005 — Kriteria dan SAW awal

`tests/criteria.rs`, `tests/saw.rs`, dan `tests/recommendations.rs` memeriksa validasi, kesiapan, snapshot, penggunaan ulang hasil, perlindungan kriteria, harga manual dan penerapan. Perlu perluasan uji bobot, rentang, nilai nol, histori serta regresi MySQL dan browser.

### REQ-006–REQ-007 — Paket, promosi, dashboard dan impor

`tests/bundles.rs`, `tests/promotions.rs`, `tests/dashboard.rs` dan `tests/imports.rs` memeriksa aturan utama, snapshot, ekspor dan validasi impor. Seluruh suite berisi 42 tes lulus pada SQLite dan MySQL 8.4.13 terisolasi; cakupan ini belum membuktikan kesesuaian semua aturan bisnis.
