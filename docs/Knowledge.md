# Knowledge: Pricing for Your Business

## Aturan pemeliharaan graph

- Gunakan satu ID stabil per konsep, misalnya `K-001`.
- Tulis relasi bertipe dan tautkan ke konsep tujuan.
- Catat sumber dan tanggal verifikasi. Bedakan fakta, keputusan, dan asumsi.
- Saat keputusan berubah, tautkan penggantinya tanpa menghilangkan konteks lama.
- Gunakan `TODO` untuk informasi yang belum diketahui dan jangan simpan rahasia.

## Konsep

### K-001

- Nama: Tahap awal repositori
- Ringkasan: Checkout awal tidak memiliki kode, manifest, atau commit.
- Status: Terkonfirmasi
- Sumber: Pemeriksaan working tree lokal, 2026-12-15 WIB.

Relasi:

- didokumentasikan dengan → [K-002](#k-002)

### K-002

- Nama: Pola dokumentasi PAL
- Ringkasan: README dan AGENTS di root serta sepuluh dokumen di docs/.
- Status: Terkonfirmasi
- Sumber: [Peta dokumentasi](../AGENTS.md#navigasi-dokumentasi), 2026-12-15 WIB.

## Pertanyaan terbuka

- TODO: [Pertanyaan, konsep terkait, serta bukti yang dibutuhkan]

## K-003 — Arah produk

- Keputusan: satu instalasi untuk satu usaha kuliner; proyek menggunakan lisensi MIT dan Laravel Rust beta.
- Sumber: keputusan pemilik proyek, 16 Desember 2026.
- Diuraikan di → [PRD](PRD.md) dan [Architecture](Architecture.md).

## K-004 — Penyimpanan kategori dan menu awal

- Kategori memakai kunci unik hasil normalisasi; menu memakai desimal untuk harga dan margin serta timestamp arsip.
- Bukti → [Schema](Schema.md#req-002--kategori-dan-menu-awal), [Report](Report.md#2026-12-16--task-002--kategori-dan-menu-awal).

## K-005 — Bahan dan HPP dasar

- HPP dihitung dari jumlah komposisi dan harga satuan bahan terkini; menu tanpa komposisi belum memiliki HPP.
- Bukti → [Architecture](Architecture.md#bahan-dan-hpp), [Quality](Quality.md#req-002--bahan-dan-komposisi).

## K-006 — Ringkasan harga

- Margin aktual memakai harga tersimpan dan HPP terkini; rata-rata pasar memakai seluruh observasi menu aktif.
- Bukti → [Architecture](Architecture.md#harga-dan-pasar), [Quality](Quality.md#req-003--harga-dan-pasar).

## K-007 — Snapshot penjualan

- Harga dan HPP saat mencatat penjualan dipertahankan saat koreksi jumlah, tanggal atau catatan; penggantian dan penggabungan memiliki aturan snapshot tersendiri.
- Bukti → [Architecture](Architecture.md#penjualan-dan-performa-awal), [Quality](Quality.md#req-004--penjualan).

## K-008 — Penilaian dan rekomendasi

- Hasil SAW menyimpan snapshot dan detail kontribusi; rekomendasi dihitung server dan penerapan dicatat dalam riwayat harga.
- Bukti → [Architecture](Architecture.md#kriteria-saw-dan-rekomendasi-awal).

## K-009 — Impor dan pengujian terisolasi

- Impor CSV/XLSX dibatasi ukuran dan jumlah baris; dashboard memakai snapshot penjualan.
- Bukti → [Architecture](Architecture.md#impor-dashboard-paket-dan-promosi), [Report](Report.md#2026-12-16--task-002--prototipe-dan-validasi).
