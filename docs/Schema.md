# Skema: Pricing for Your Business

Belum ada skema, penyimpanan, atau kontrak data yang diterapkan.

## Cakupan dan status

[Data yang dicakup, sumber data, dan apakah skema sudah diterapkan atau masih rancangan.]

## Entitas dan relasi

| Entitas | Fungsi | Kunci utama | Relasi dan kardinalitas |
| --- | --- | --- | --- |
| [Entitas] | [Fungsi dan sumber] | [Kolom atau ID] | [Relasi, kunci asing, dan kardinalitas] |

## Kamus data

| Entitas.kolom | Tipe atau format | Wajib | Aturan, nilai baku, dan contoh sintetis |
| --- | --- | --- | --- |
| [entitas.kolom] | [Tipe] | [Ya atau tidak] | [Validasi, keunikan, atau nilai yang diizinkan] |

## Kontrak dan perubahan

- Kontrak masuk dan keluar: [Sumber, versi, format, dan aturan validasi]
- Perilaku data tidak valid: [Respons atau prosedur koreksi]
- Migrasi dan kompatibilitas: [Lokasi migrasi, dampak perubahan, dan cara memverifikasi]
- Privasi dan retensi: [Klasifikasi data, akses, masa simpan, dan penghapusan]

## Pertanyaan terbuka

- TODO: [Definisi, batas, atau aturan data yang belum pasti]

## REQ-001 — Akun dan sesi aktual

Migrasi awal membuat `users` dengan nama pengguna unik, hash kata sandi, remember token, dan timestamp; `sessions` menyimpan sesi. Skema domain bisnis belum tersedia. SQLite diuji in-memory; MySQL 8 belum diuji.

## REQ-002 — Kategori dan menu awal

`categories` menyimpan nama dan hash unik nama yang dinormalisasi. `menus` merujuk kategori, menyimpan nama, harga jual dan margin desimal, waktu arsip dan timestamp. `price_histories` merekam harga lama dan baru, pengguna serta waktu perubahan. Migrasi teruji pada SQLite dan MySQL 8.4.13. `ingredients` menyimpan nama, jenis, satuan, harga dan pemasok. `menu_ingredients` menghubungkan menu dengan bahan dan jumlah, dengan kunci unik pasangan menu-bahan serta foreign key.

## REQ-003 — Harga pasar

`market_prices` menyimpan menu, kompetitor, harga desimal dan tanggal observasi beserta timestamp; foreign key menjaga relasi. Migrasi diuji pada SQLite dan MySQL 8.4.13.

## REQ-004 — Penjualan awal

`sales` menyimpan menu, tanggal, jumlah, catatan, pengguna dan snapshot nullable harga/HPP; pasangan menu-tanggal unik. `sale_changes` menyimpan perubahan jumlah dan pengguna. Penghapusan penjualan menghapus riwayat terkait.

## REQ-005 — Penilaian awal

`criteria` menyimpan kriteria dan bobot. `saw_runs`, `saw_results`, dan `saw_details` menyimpan perhitungan dan snapshot. `recommendations` menyimpan harga yang disarankan dan waktu penerapan. Migrasi memerlukan pengujian ulang MySQL setelah perubahan terakhir.
