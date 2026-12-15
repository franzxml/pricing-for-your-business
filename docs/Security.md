# Keamanan: Pricing for Your Business

Belum ada kode atau kontrol aplikasi yang diterapkan; tabel berikut adalah panduan pencatatan.

## Cakupan, aset, dan risiko

| Aset atau proses | Risiko | Kontrol | Bukti dan status |
| --- | --- | --- | --- |
| [Aset] | [Yang bisa terjadi dan dampaknya] | [Pencegahan, deteksi, atau pemulihan] | [Bukti; sudah diterapkan atau rencana] |

## Akses dan izin

- Autentikasi: [Metode dan persyaratan akses]
- Otorisasi: [Peran, izin minimum, serta peninjauan dan pencabutan akses]
- Audit: [Tindakan yang dicatat dan siapa yang boleh membaca catatan]

## Data, rahasia, dan dependensi

- Data: [Klasifikasi, penyimpanan, retensi, penghapusan, dan cadangan]
- Rahasia: [Lokasi penyimpanan resmi, pemilik, serta prosedur rotasi dan pencabutan]
- Dependensi dan konfigurasi: [Pembaruan, pemeriksaan, dan pemisahan lingkungan]

Jangan tulis kredensial atau data sensitif asli di dokumen; gunakan contoh sintetis.

## Pelaporan dan penanganan insiden

1. Laporkan melalui [kanal privat dan penanggung jawab].
2. Tinjau [dampak dan tingkat keparahan tanpa menyebarkan data sensitif].
3. Jalankan [pembatasan dampak, pemulihan, dan verifikasi].
4. Catat [hasil, tindak lanjut, dan pemiliknya].

## Pemeriksaan dan pertanyaan terbuka

- Verifikasi: [Cara menguji kontrol dan hasil terakhir]
- TODO: [Risiko yang belum ditangani, pemilik, dan target]

## REQ-001 — Autentikasi yang diterapkan

Nama pengguna dan kata sandi diperiksa melalui guard sesi Laravel Rust. Login memperbarui ID sesi; logout mengakhiri sesi dan memperbarui token CSRF. Form login/logout memakai CSRF. Cookie dikonfigurasi berakhir bersama sesi browser dengan batas tidak aktif 120 menit pada contoh konfigurasi. Akun dibuat interaktif melalui `admin:create`; seeder tidak membuat akun tetap. Tidak ada pembatas percobaan login yang ditambahkan.

Tes SQLite memeriksa akses tamu, login, kata sandi salah, logout, pembuatan akun, dan atribut cookie sesi tamu serta login. Perilaku browser, CSRF lintas origin, dan MySQL 8 belum diverifikasi. Kebijakan pemulihan akun dan penanganan produksi masih TODO.

## REQ-004 — Penjualan

Penjualan dilindungi sesi dan validasi server; koreksi jumlah mencatat pengguna. Pengujian otomatis memeriksa retensi snapshot, penggabungan, penggantian menu dan input tidak valid. Audit keamanan, impor dan browser masih perlu diuji.
