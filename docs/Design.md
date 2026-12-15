# Desain: Pricing for Your Business

Antarmuka sederhana dirender di server. Sebagian alur telah diperiksa dengan data uji; rancangan visual dan aksesibilitas menyeluruh belum diverifikasi.

## Tujuan desain

- Pengguna: [Orang yang dituju dan konteks penggunaan]
- Kebutuhan: [Masalah pengalaman yang hendak diselesaikan]
- Prinsip: [Pedoman yang membantu memilih antaralternatif]

## Alur pengalaman pengguna

| Langkah | Tindakan pengguna | Respons sistem | Kondisi alternatif |
| --- | --- | --- | --- |
| [Tahap] | [Tindakan dan tujuan] | [Umpan balik yang tampil] | [Kosong, memuat, gagal, atau tidak punya akses] |

## Tampilan dan konten

- Referensi rancangan: [Tautan prototipe atau berkas desain]
- Komponen dan keadaan: [Komponen utama serta perilakunya]
- Bahasa: [Istilah, format, dan contoh salinan yang penting]
- Aksesibilitas: [Navigasi, kontras, label, atau kebutuhan lain yang perlu diuji]

## Validasi desain

| Skenario | Cara menguji | Hasil yang diharapkan | Temuan |
| --- | --- | --- | --- |
| [Skenario] | [Metode] | [Perilaku yang bisa diamati] | [Temuan atau belum diuji] |

## Batas dan pertanyaan terbuka

- Di luar cakupan: [Hal yang tidak dirancang]
- TODO: [Pilihan yang belum disepakati]

## REQ-002 — Antarmuka menu awal

Halaman menu sederhana menyediakan tambah, ubah, arsip, pemulihan, pencarian, kategori, dan pilihan jumlah baris. Data bahan serta impor CSV tersedia. Belum ada pengujian visual atau aksesibilitas menyeluruh.

## REQ-002 — Bahan dan komposisi

Halaman bahan menyediakan tambah, ubah, pencarian nama/supplier, filter jenis, hapus dan paginasi. Halaman komposisi menyediakan tambah, ubah jumlah, hapus bahan serta HPP per porsi. Belum ada pengujian visual atau aksesibilitas menyeluruh.

## REQ-003 — Harga dan pasar

Halaman harga menampilkan HPP, margin aktual serta estimasi harga dari target. Halaman pasar menyediakan data kompetitor, tanggal, rata-rata, filter menu dan paginasi. Pemeriksaan visual dan aksesibilitas menyeluruh belum dilakukan.

## REQ-004 — Penjualan dan performa awal

Form dasar menyediakan pencatatan dan koreksi satu baris. Analisis menyediakan filter tanggal, pencarian, status dan paginasi. Input massal dan impor CSV/XLSX tersedia.

## REQ-005 — Penilaian awal

Kriteria dan bobot, riwayat SAW, detail kontribusi serta rekomendasi tersedia dalam tampilan sederhana. Harga rekomendasi hanya baca dan penerapannya memerlukan tombol. Pengujian visual belum dilakukan.

## Pemeriksaan browser lokal

Login, pembuatan kategori, menu dan bahan serta penambahan komposisi diperiksa pada instalasi SQLite terisolasi. Contoh 100 gram × 10 menghasilkan HPP 1.000. Pemeriksaan ini bukan pengujian menyeluruh atau validasi perangkat seluler.
