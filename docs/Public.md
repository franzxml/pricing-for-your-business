# Public: Pricing for Your Business

Visibilitas remote dan izin publikasi belum diverifikasi. Kebijakan di bawah adalah rencana, bukan persetujuan push.

**Dokumen internal. Jangan sertakan dalam salinan publik secara default.** Ini daftar keputusan publikasi, bukan mekanisme yang menyembunyikan berkas di GitHub. Jangan tulis nilai rahasia atau menyalin data asli ke sini.

## Tujuan dan ruang lingkup

- Tujuan versi publik: [misalnya portofolio, demo, atau rilis open source]
- Repositori asal: [repositori privat yang tetap menjadi sumber utama]
- Target dan visibilitas: [owner/repo publik terpisah, atau laman demo tanpa kode jika itu sudah cukup]
- Pemilik persetujuan: [nama/peran]; status: [rancangan/disetujui]; tanggal: [YYYY-MM-DD]
- Dasar izin: [lisensi, persetujuan pemilik konten, dan atribusi yang wajib dipertahankan]

**Default privat:** Hanya berkas yang disetujui secara eksplisit boleh masuk salinan publik. Yang belum diputuskan tetap privat. Jangan mengubah repo asal menjadi publik hanya untuk memamerkan sebagian proyek.

## Daftar keputusan publikasi

| Path atau jenis konten | Keputusan | Alasan atau pengganti publik | Pemeriksaan |
| --- | --- | --- | --- |
| README demo, kode pilihan, atau aset yang boleh dibagikan | Publik setelah disetujui | Simpan atribusi dan lisensi yang diwajibkan | Tinjau isi dan hak distribusi |
| Konfigurasi lokal, token, kredensial, dan kunci | Privat | Gunakan `.env.example` dengan nama variabel dan nilai dummy | Periksa ekspor, riwayat yang ikut dikirim, dan hasil build |
| Data pengguna, fixture real, dump, backup, dan log | Privat | Buat data sintetis dari awal | Periksa sampel, metadata, serta artefak uji |
| Dokumen internal, kode milik klien, atau aset berlisensi terbatas | Privat kecuali disetujui | Buat ringkasan publik atau keluarkan seluruhnya | Periksa kepemilikan dan izin |
| Tangkapan layar, demo, dan contoh request | Sanitasi sebelum publik | Ganti nama, email, URL internal, dan data nyata dengan contoh | Periksa isi visual, lampiran, dan metadata |
| `Public.md` dan daftar peninjauan internal | Privat | README publik cukup menjelaskan cakupan demo | Pastikan tidak ikut disalin |
| [Path tambahan] | [Publik / Sanitasi / Privat] | [Alasan atau pengganti] | [Bukti dan peninjau] |

**Sanitasi** berarti membuat versi baru yang sudah dibersihkan, bukan hanya menyembunyikan teks atau mengubah nama file.

## Prosedur sebelum push

1. Tinjau allowlist dan izin publikasi. Jika hanya perlu menunjukkan hasil, pertimbangkan demo atau tangkapan layar yang disanitasi tanpa memublikasikan kode.
2. Buat salinan di direktori terpisah dari allowlist. Jika memakai repo publik, inisialisasi riwayat Git baru di salinan itu. Jangan salin `.git` atau push branch/tag dari repo privat. `.gitignore` tidak menghapus berkas yang sudah terlacak atau ikut dalam riwayat.
3. Periksa berkas yang akan di-commit, lalu commit yang akan dikirim sebelum push. Tinjau source, aset, arsip, metadata, workflow dan keluaran CI, konfigurasi, tautan internal, serta bundle demo bila ada. Jalankan pemindaian rahasia dan cek manual; hasil pemindaian yang bersih bukan pengganti review.
4. Verifikasi remote, cabang, dan target publikasi. Catat daftar berkas yang disetujui, peninjau, tanggal, dan bukti pemeriksaan. Publikasikan hanya setelah persetujuan eksplisit atas isi dan tujuan.
5. Sebelum push, ikuti README publik dari salinan bersih sebagai orang luar, tanpa akun berizin ke repo asal. Pastikan tidak ada tautan ke dokumen privat dan demo, instalasi, atau build yang dijanjikan bisa dipakai tanpa akses privat. Jika luaran memang hanya dokumentasi atau demo statis, verifikasi sesuai cakupannya, bukan memaksakan tes aplikasi penuh.
6. Setelah publikasi, ulangi cek melalui tampilan publik tanpa sesi berizin dan cocokkan isinya. Jika rahasia terlanjur terekspos, segera laporkan dan cabut atau rotasi kredensial; menghapus berkas atau menjadikan repo privat kembali tidak menjamin semua salinan hilang.

Referensi: [Konsekuensi perubahan visibilitas repositori](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/setting-repository-visibility).
