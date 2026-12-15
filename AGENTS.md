# Panduan Agent dan Kontributor: Pricing for Your Business

## Konteks dan batas pekerjaan

- Tujuan proyek: aplikasi open source untuk mengelola harga dan performa satu usaha kuliner; lihat PRD.
- Cakupan panduan: seluruh repositori ini
- Batas perubahan: jangan membuat asumsi produk, mengubah visibilitas, atau melakukan commit, push, atau deploy tanpa persetujuan eksplisit.

## Navigasi dokumentasi

Mulai dengan README dan AGENTS, lalu buka dokumen yang sesuai dengan pekerjaan. Gunakan tautan berikut; jangan menduplikasi sumber acuan.

| Dokumen | Baca saat | Perbarui ketika |
| --- | --- | --- |
| [README](README.md) | Mengenali proyek, menjalankan lokal, atau mencari dokumen | Setup, status, atau indeks berubah |
| [AGENTS](AGENTS.md) | Memulai pekerjaan, memilih konvensi stack, atau menyiapkan commit | Aturan kerja, stack, atau perintah verifikasi berubah |
| [PRD](docs/PRD.md) | Menentukan tujuan produk, kebutuhan, dan cakupan | Kebutuhan, aturan bisnis, atau kriteria produk berubah |
| [Design](docs/Design.md) | Mengubah alur, tampilan, atau aksesibilitas | Pengalaman pengguna, komponen, atau temuan validasi desain berubah |
| [Architecture](docs/Architecture.md) | Menelusuri pohon direktori, batas komponen, dan alur sistem | Struktur, integrasi, atau keputusan teknis berubah |
| [Schema](docs/Schema.md) | Mengubah model, kontrak, atau migrasi data | Entitas, relasi, validasi, atau kontrak data berubah |
| [Security](docs/Security.md) | Menangani akses, rahasia, data sensitif, atau insiden | Risiko, kontrol, atau penanggung jawab berubah |
| [Knowledge](docs/Knowledge.md) | Mencari keputusan terdahulu, konteks, dan sumber bukti | Fakta, keputusan, atau relasi antardokumen berubah |
| [Task](docs/Task.md) | Menentukan lingkup, luaran, dan kriteria tugas | Spesifikasi atau kriteria penerimaan tugas berubah |
| [Report](docs/Report.md) | Mengecek status, hambatan, dan bukti aktual | Ada hasil, verifikasi, atau perubahan status |
| [Quality](docs/Quality.md) | Menentukan cakupan tes E2E atau pemeriksaan wajib CI | Skenario, perintah uji, atau kebijakan quality gate berubah |
| [Public](docs/Public.md) | Menyiapkan demo atau salinan publik dari proyek privat | Isi yang diizinkan, sanitasi, atau target publikasi berubah |

Untuk perubahan produk, telusuri kebutuhan di PRD → spesifikasi di Task → skenario uji di Quality atau dokumen verifikasi yang dipakai → hasil aktual di Report. Gunakan ID yang sama dan tautkan ke sumbernya. Jadikan spesifikasi dan keputusan yang sudah dikonfirmasi sebagai acuan. Tandai informasi yang belum diketahui dengan `TODO`; jangan mengarang kondisi proyek.

## Stack dan cara kerja

- Stack yang dipilih: Laravel Rust 0.x (beta), Rust, SQLite untuk pengembangan dan MySQL 8 untuk produksi. Versi dependency terkunci dan hasil pengujian dicatat setelah tersedia.
- Siapkan lingkungan: Rust 1.99 atau lebih baru; gunakan lockfile. Langkah setup lokal tersedia di README; verifikasi deployment terpisah.
- Jalankan proyek: ikuti langkah setup lokal di README.
- Verifikasi: `cargo fmt --all --check` dan `cargo test --locked`; uji SQLite dan alur penting MySQL 8 serta periksa tautan dan diff.
- Konvensi: pertahankan Markdown sebagai sumber dokumentasi; tambahkan aturan stack hanya setelah terverifikasi.

## Protokol coding per stack

Sebelum menulis atau mengubah kode:

1. **Identifikasi stack dan versi yang benar-benar dipakai.** Periksa manifest, lockfile, pengaturan runtime, konfigurasi CI/deploy, dan kode di area yang akan diubah. Catat path bukti. Bedakan rentang versi deklaratif, versi yang dikunci, dan versi runtime yang terverifikasi. Di monorepo, periksa paket yang terdampak, bukan hanya root. Jangan menebak versi atau mencatat nilai rahasia.
2. **Verifikasi praktik terbaik yang relevan.** Baca dokumentasi resmi yang cocok dengan versi tersebut. Utamakan panduan resmi, spesifikasi, catatan rilis atau migrasi, dan dokumentasi yang disertakan paket jika tersedia. Tautkan halaman atau bagian yang mendukung setiap aturan. Jangan menyalin rekomendasi versi terbaru ke versi lama tanpa memeriksa kompatibilitas.
3. **Dokumentasikan standar di `AGENTS.md` repositori target sebelum coding.** Buat file jika belum ada. Jika aturan sudah ada dan masih berlaku, gunakan kembali tanpa duplikasi; tambahkan yang kurang. Untuk tiap teknologi yang relevan, catat versi dan bukti lokal, aturan yang dapat diperiksa, cakupan, serta judul/tautan sumber resmi dan versi yang dicakupnya. Bedakan persyaratan upstream dari konvensi proyek. Jika keduanya bertentangan atau sumber belum terverifikasi, catat `TODO`, dampak, dan keputusan yang dibutuhkan. Jangan mengadopsi rekomendasi yang bertentangan dengan kebijakan proyek tanpa persetujuan.
4. **Implementasikan lalu verifikasi.** Ikuti standar yang ditetapkan dan jalankan pemeriksaan yang relevan, misalnya lint, format, typecheck, dan tes dengan perintah repositori. Tinjau diff terhadap aturan di `AGENTS.md`; laporkan hasil aktual dan apa yang belum diperiksa. Tinjau ulang standar jika versi, konfigurasi, atau keputusan proyek berubah.

### Standar proyek per teknologi

Isi satu baris per aturan yang relevan. Tulis aturan spesifik, misalnya pola yang wajib dipakai untuk akses data atau lokasi file pengujian, alih-alih hanya menulis “ikuti best practice”.

| Teknologi dan versi | Bukti di repositori | Standar yang diterapkan dan cakupannya | Referensi resmi (judul, tautan, versi) | Cara memeriksa / pengecualian |
| --- | --- | --- | --- | --- |
| Rust / Laravel Rust 0.x beta | `Cargo.toml` dan `Cargo.lock` | Gunakan validasi server, sesi, CSRF, dan template MiniJinja; pertahankan lockfile dan catat versi terpasang. | [Laravel Rust installation](https://laravel.com/rust/docs/installation), [templates](https://laravel.com/rust/docs/templates), [testing](https://laravel.com/rust/docs/testing), [authentication](https://laravel.com/rust/docs/authentication) | Jalankan cargo fmt dan cargo test; verifikasi versi aktual setelah bootstrap. |
| SHA-256 (`sha2` 0.10) | `Cargo.toml` dan `Cargo.lock` | Gunakan hanya untuk kunci pencarian kategori, bukan hash kata sandi; autentikasi memakai hash framework. | [RustCrypto SHA-2](https://docs.rs/sha2/0.10/sha2/) | Uji normalisasi dan duplikasi pada SQLite dan MySQL. |
| CSV (`csv` 1.4) | `Cargo.toml` dan `Cargo.lock` | Gunakan parser/penulis CSV, validasi ukuran dan baris, serta lindungi sel teks ekspor dari formula spreadsheet. | [Rust csv 1.4](https://docs.rs/csv/1.4.0/csv/) | Uji karakter kutip, BOM, rumus dan batas impor. |
| Calamine 0.40 | `Cargo.toml` dan `Cargo.lock` | Baca workbook unggahan hanya pada lingkungan terisolasi, batasi ukuran dan baris, serta validasi seluruh sel sebelum menyimpan. | [Calamine 0.40](https://docs.rs/calamine/0.40.0/calamine/) | Uji XLSX, format salah, batas ukuran dan transaksi; periksa risiko ekspansi arsip. |
| zip 9.9 | `Cargo.toml` dan `Cargo.lock` | Periksa ukuran dekompresi dan jumlah entri workbook tanpa mengekstrak path unggahan. | [ZipArchive 9.9](https://docs.rs/zip/9.9.0/zip/read/struct.ZipArchive.html) | Tolak arsip yang melampaui batas atau metadata tidak valid. |
| SQLite dan MySQL 8 | Konfigurasi dan migrasi setelah bootstrap | Uji migrasi serta alur penting pada kedua database terisolasi. | [Laravel Rust database](https://laravel.com/rust/docs/database) | Suite telah diuji pada MySQL 8.4 terisolasi; gunakan database uji yang boleh dikosongkan. |

## Perubahan dan dokumentasi

- Jaga perubahan tetap sesuai ruang lingkup. Jangan timpa pekerjaan yang tidak terkait.
- Catat spesifikasi di `Task.md` dan hasil, bukti, serta batas verifikasi di `Report.md`. Jika ada `Quality.md`, ikuti matriks E2E dan pemeriksaan wajib yang tercatat di sana.
- Perbarui README dan dokumen terdampak bila perilaku, struktur, atau keputusan berubah.
- Pemeriksaan dan otorisasi: tinjau diff dan tautan lokal; jangan commit, push, atau deploy tanpa instruksi eksplisit. Jangan force push.

- Sebelum membuat salinan publik, ikuti `Public.md` jika tersedia. Jika lingkup publik belum disetujui, jangan publikasikan apa pun.

## Pesan commit

Setiap pesan commit yang dibuat untuk proyek **wajib** mengikuti [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/). Periksa pesan sebelum membuat commit, termasuk pesan akhir jika pekerjaan digabung dengan squash.

```text
<type>[(<scope>)][!]: <deskripsi singkat>

[body opsional]

[footer opsional]
```

- Gunakan `feat` untuk fitur baru dan `fix` untuk perbaikan bug. Jenis lain seperti `docs`, `refactor`, `test`, atau `chore` boleh dipakai sesuai perubahan dan aturan proyek.
- Scope opsional. Jika dipakai, tulis nama area yang terdampak dalam tanda kurung. Deskripsi singkat wajib dan langsung mengikuti titik dua serta satu spasi.
- Body dan footer opsional. Pisahkan body dari judul dengan satu baris kosong; pisahkan footer dari body, atau dari judul bila tidak ada body, dengan satu baris kosong. Footer biasa memakai token tanpa spasi dan pemisah `: ` atau ` #`, misalnya `Refs: #42`.
- Untuk perubahan yang memutus kompatibilitas, tambahkan `!` tepat sebelum titik dua atau footer `BREAKING CHANGE: <penjelasan>`. Keduanya boleh dipakai. Jika hanya memakai `!`, jelaskan perubahan yang memutus kompatibilitas pada deskripsi.

### Larangan atribusi AI

Jangan mencantumkan atribusi kepada AI di bagian mana pun dari pesan commit, termasuk judul, body, footer, dan trailer. Ini mencakup frasa seperti `kontribusi by AI`, `Generated-by: AI`, `Co-authored-by: AI`, serta variasinya yang menyebut nama asisten, bot, atau model AI sebagai pembuat atau kontributor. Periksa juga pesan squash dan trailer yang ditambahkan otomatis sebelum menyimpan commit.

Contoh:

```text
docs(readme): tambahkan langkah instalasi
fix(auth): cegah sesi kedaluwarsa dipakai ulang
feat(api)!: ganti skema respons profil
```
