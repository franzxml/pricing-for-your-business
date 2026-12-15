# Daftar dan Spesifikasi Tugas: Pricing for Your Business

Gunakan dokumen ini untuk menetapkan apa yang perlu dikerjakan. Catat progres dan hasilnya di [Report.md](Report.md). Pertahankan ID tugas yang sama di kedua dokumen.

## Ringkasan proyek

- Tujuan: membangun aplikasi penetapan harga untuk satu usaha kuliner.
- Referensi: [Panduan kontribusi](../AGENTS.md) dan [PRD](PRD.md).
- Batasan umum: identitas proyek sendiri; tidak ada migrasi data dari aplikasi lain.

## Daftar tugas

| ID | Tugas | Penanggung jawab | Prioritas | Tenggat | Dependensi |
| --- | --- | --- | --- | --- | --- |
| [TASK-001](#task-001) | Adopsi 12 template PAL | Pemelihara repositori | Sedang | Belum ditetapkan | Tidak ada |

## Spesifikasi tugas

Salin bagian ini untuk setiap tugas dan perbarui ID serta tautannya di daftar tugas.

### TASK-001

- Judul: Adopsi 12 template PAL
- Tujuan: Siapkan dokumen yang konsisten dengan template PAL.
- Ruang lingkup: 12 dokumen dan peta navigasi.
- Di luar ruang lingkup: Kode, workflow, commit, dan push.
- Kebutuhan dan batasan: Ikuti template lokal PAL; jangan menetapkan stack yang belum ada.
- Luaran: README dan AGENTS di root; sepuluh Markdown di docs/.

#### Kriteria penerimaan

- [x] Tepat 12 dokumen, dan semua tautan lokal mengarah ke berkas serta bagian yang ada.
- [x] Tidak ada sumber aplikasi atau workflow yang ditambahkan.

#### Pertanyaan terbuka

- Catatan historis: cakupan dan stack telah ditetapkan pada TASK-002.

## TASK-002 — Implementasi aplikasi

Acuan: [REQ-001–REQ-007](PRD.md#cakupan-versi-pertama). Bangun seluruh fitur secara bertahap dengan identitas baru.

1. Fondasi, database, login dan sesi.
2. Menu, kategori, bahan, resep dan HPP.
3. Harga jual, margin dan harga pasar.
4. Penjualan, koreksi, impor dan analisis performa.
5. Kriteria, SAW dan rekomendasi.
6. Bundling dan promosi.
7. Dashboard, ekspor dan uji menyeluruh.

Kriteria: setiap alur menyediakan validasi dan tes kasus gagal; uji SQLite, serta migrasi dan alur penting MySQL 8. Laporkan hasil aktual dalam [Report](Report.md). Status: belum selesai.

## TASK-003 — Deskripsi repositori dan bahasa README

Tambahkan deskripsi repositori GitHub dalam bahasa Inggris dan terjemahkan README ke bahasa Inggris. Pertahankan status prototipe, perintah setup, lisensi dan atribusi. Periksa tautan serta deskripsi yang tersimpan, catat hasil di [Report](Report.md), dan kirim perubahan ke `main`.
