# Business Requirements Document (BRD)

## Portofolio V2 — Situs Portofolio Pribadi

| Item | Keterangan |
|---|---|
| Nama produk | Portofolio V2 (`personal-web`) |
| Jenis dokumen | Business Requirements Document (BRD) |
| Versi dokumen | 1.0 — Draf |
| Tanggal | 26 Desember 2026 |
| Status | Draf; menunggu peninjauan pemilik produk |
| Pemilik dokumen | Pemilik portofolio (Product Owner) |
| Dokumen terkait | [PRD](./PRD.md) |
| Basis penyusunan | Analisis model data, migrasi, rute, handler, dan tes pada kode sumber (`src/models/`, `database/migrations/`, `src/routes/`, `src/http/handlers/`, `tests/`). Belum ada wawancara formal dengan pemangku kepentingan |

> **Cara membaca status.** Status kebutuhan mengacu pada kondisi kode per 26 Desember 2026:
> **Selesai** = tersedia dan berjalan; **Sebagian** = sebagian cakupan tersedia; **Model saja** = struktur data tersedia, fungsi belum;
> **Belum ada** = belum dimulai. Detail teknis tiap kebutuhan ada di PRD (kolom "Keterkaitan PRD").

---

## 1. Ringkasan Eksekutif

Portofolio V2 adalah sistem web portofolio pribadi yang memusatkan identitas profesional pemilik — profil, pengalaman kerja, proyek, keterampilan, pendidikan, sertifikasi, dan kanal kontak — dalam satu situs yang dapat dikelola sendiri. Selain menjadi etalase karya, sistem ini menampung pesan masuk (inquiry) dari pengunjung dan menyediakan area administrasi bagi pemilik untuk mengelola seluruh konten dan menindaklanjuti pesan.

Lapisan data untuk seluruh kebutuhan bisnis sudah dirancang (12 entitas domain dan 1 tabel relasi). Namun implementasi ujung-ke-ujung saat ini baru mencakup login administrator dan pengelolaan kontak. Dokumen ini menetapkan kebutuhan bisnis, aturan bisnis, proses, metrik keberhasilan, dan risiko yang menjadi acuan penyelesaian produk; kebutuhan fungsional yang terperinci dituangkan dalam PRD.

---

## 2. Konteks Bisnis dan Pernyataan Masalah

**Konteks.** Pemilik portofolio membutuhkan kanal resmi yang dikelola sendiri untuk menunjukkan kredibilitas profesional dan karya kepada perekrut, calon klien, dan calon kolaborator.

**Pernyataan masalah** (diturunkan dari desain produk dan model data; perlu dikonfirmasi pemilik):

- Informasi profesional dan bukti karya tersebar di beberapa kanal (dokumen lamaran, media sosial profesional, tautan proyek) sehingga sulit dilihat sebagai satu kesatuan.
- Pembaruan portofolio bergantung pada proses manual atau perubahan teknis, sehingga cepat usang.
- Minat pengunjung tidak tercatat; tidak ada kanal terstruktur untuk menerima dan melacak pesan.
- Kredensial (pendidikan, sertifikasi) dan studi kasus proyek tidak tersaji bersama konteks yang cukup untuk meyakinkan pengunjung.

**Peluang.** Satu situs terkelola yang memuat profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, kontak, dan formulir pesan akan memperkuat kesan profesional sekaligus menangkap minat pengunjung sebagai pesan yang dapat ditindaklanjuti.

---

## 3. Tujuan Bisnis dan Manfaat

| ID | Tujuan bisnis | Manfaat yang diharapkan |
|---|---|---|
| BO-01 | Menyediakan satu sumber resmi untuk identitas dan kredensial profesional pemilik | Pengunjung memperoleh gambaran utuh dalam satu kunjungan |
| BO-02 | Meningkatkan kredibilitas melalui bukti karya yang terstruktur | Perekrut dan klien dapat menilai kemampuan berdasarkan proyek, tautan, gambar, dan teknologi |
| BO-03 | Mempermudah pengunjung menghubungi pemilik | Berkurangnya hambatan untuk menghubungi; kanal kontak selalu mutakhir |
| BO-04 | Memberdayakan pemilik mengelola seluruh konten secara mandiri | Pembaruan tidak bergantung pada pengembang dan tidak memerlukan deploy ulang |
| BO-05 | Menyediakan kanal pesan masuk yang tercatat dan terlacak | Tidak ada peluang yang hilang; tindak lanjut dapat dipantau |
| BO-06 | Menjaga operasional tetap ringan dan terkendali | Biaya dan risiko operasional rendah: satu administrator, satu aplikasi, media di penyimpanan objek |
| BO-07 | Menyediakan dasar pengukuran minat pengunjung | Keputusan perbaikan konten berbasis data pesan masuk |

---

## 4. Ruang Lingkup Bisnis

### 4.1 Kapabilitas dalam lingkup (MVP)

| Kapabilitas | Deskripsi bisnis |
|---|---|
| Profil profesional | Menampilkan identitas, tagline, narasi, lokasi, dan avatar pemilik |
| Riwayat pengalaman | Menampilkan pengalaman kerja: perusahaan, peran, jenis kerja, periode, uraian |
| Galeri proyek | Menampilkan proyek dengan ringkasan, uraian, periode, proyek unggulan, proyek terkait pengalaman, teknologi, tautan, dan gambar |
| Katalog keterampilan | Kategori keterampilan dan tools berikon, berurutan tampil |
| Kredensial | Pendidikan dan sertifikasi, termasuk tautan verifikasi kredensial |
| Kanal kontak | Tautan kontak berikon yang dapat diaktifkan/nonaktifkan dan diurutkan |
| Pesan masuk | Formulir kontak publik dan kotak masuk dengan status tindak lanjut |
| Administrasi | Login administrator, pengelolaan seluruh konten, pengelolaan pesan |
| Keandalan konten | Penghapusan lunak yang dapat dipulihkan, pengelolaan media yang bersih |
| Situs publik | Halaman beranda dan detail proyek yang responsif, ramah mode gelap, dan siap SEO dasar |
| Operasional | Health check dan endpoint versi untuk pemantauan layanan |

### 4.2 Di luar lingkup

- Multi-pengguna, multi-portofolio, atau multi-tenant.
- Pendaftaran publik, login sosial, MFA.
- Blog/artikel, komentar, komunitas, e-commerce, pembayaran, pemesanan.
- Aplikasi seluler native.
- Analitik kunjungan lanjutan.
- Konten multi-bahasa pada MVP.
- ATS/portal rekrutmen dan manajemen proyek klien.

---

## 5. Pemangku Kepentingan dan Peran

| Pemangku kepentingan | Peran | Kepentingan | Tanggung jawab utama |
|---|---|---|---|
| Pemilik portofolio | Product Owner, Administrator, Pemilik konten | Portofolio kredibel, mudah diperbarui, pesan tertindak lanjut | Menetapkan prioritas, mengisi dan memverifikasi konten, meninjau hasil rilis, menindaklanjuti inquiry, menyetujui dokumen |
| Perekrut / Hiring Manager | Pengunjung | Menilai kecocokan kandidat dengan cepat | Tidak ada (hanya membaca dan menghubungi) |
| Klien / Calon Kolaborator | Pengunjung | Menilai kemampuan untuk kerja sama | Tidak ada (hanya membaca dan mengirim pesan) |
| Pengunjung umum | Pengunjung | Informasi profil dan kontak | Tidak ada |
| Developer / Pemelihara | Implementasi dan operasi teknis | Kebutuhan jelas, kode teruji, rilis aman | Membangun fitur sesuai PRD, menguji, mengoperasikan, menjaga keamanan |
| Administrator infrastruktur (bila terpisah) | Operasi layanan | Layanan tersedia dan aman | Hosting, basis data, RustFS, backup, rahasia, pemantauan |

---

## 6. Kebutuhan Bisnis

Prioritas memakai MoSCoW: **Must** (wajib MVP), **Should** (penting, dapat menyusul), **Could** (opsional).

| ID | Kebutuhan bisnis | Nilai / alasan | Prioritas | Keterkaitan PRD | Status saat ini |
|---|---|---|---|---|---|
| BR-01 | Menyediakan profil profesional terpusat: headline, narasi, lokasi, avatar | Kesan pertama dan konteks identitas pemilik | Must | FR-B-01..03 | Model saja |
| BR-02 | Menyajikan riwayat pengalaman kerja terstruktur: perusahaan, peran, jenis kerja, periode, uraian | Bukti rekam jejak; dasar kredibilitas | Must | FR-C-01..03 | Model saja |
| BR-03 | Menyajikan proyek dengan konteks lengkap: ringkasan, uraian, periode, kaitan pengalaman, teknologi, tautan, gambar, penanda unggulan | Bukti karya utama bagi perekrut dan klien | Must | FR-D-01..07 | Model dan skema lengkap; implementasi belum |
| BR-04 | Menyediakan katalog keterampilan terkelompok per kategori beserta tools berikon | Memudahkan pencocokan kebutuhan pengunjung | Must | FR-E-01..04 | Model saja |
| BR-05 | Menyajikan pendidikan dan sertifikasi beserta tautan verifikasi kredensial | Bukti kualifikasi dan keaslian kredensial | Must | FR-F-01..03 | Model saja |
| BR-06 | Mengelola kanal kontak (platform, nama pengguna, URL, ikon) yang dapat diaktifkan/nonaktifkan dan diurutkan tampilannya | Memudahkan pengunjung menghubungi lewat kanal pilihan | Must | FR-G-01..05, FR-G-07 | Sebagian (backend selesai; UI dan tampilan publik belum) |
| BR-07 | Menerima pesan pengunjung (nama, email, subjek opsional, isi) dan melacak tindak lanjut dengan status `unread`, `read`, `replied`, `archived` | Menangkap peluang karier/kerja sama secara terukur | Must | FR-H-01, FR-H-03, FR-H-04 | Model saja |
| BR-08 | Membatasi pengelolaan konten hanya untuk pemilik melalui login aman, tanpa pendaftaran publik, dengan pembatasan percobaan login | Melindungi integritas konten dan data | Must | FR-A-01..06 | Selesai untuk autentikasi (logout dan UI admin belum) |
| BR-09 | Menyediakan siklus hidup konten yang aman: penghapusan lunak yang dapat dipulihkan, media terkait dibersihkan, kegagalan simpan tidak menyisakan berkas yatim | Mencegah kehilangan data dan pemborosan penyimpanan | Must | FR-G-02, FR-G-03, FR-G-06, FR-D-09 | Sebagian (pola diterapkan pada kontak) |
| BR-10 | Menyajikan situs publik yang profesional, responsif, dan ramah mode gelap | Pengalaman pengunjung yang baik di semua perangkat | Must | FR-I-01..03, FR-I-05 | Sebagian |
| BR-11 | Menyediakan SEO dasar: URL slug proyek, judul dan deskripsi halaman, Open Graph | Jangkauan pencarian dan kualitas berbagi tautan | Should | FR-I-02, FR-I-04 | Belum ada |
| BR-12 | Menyediakan visibilitas operasional: health check dan endpoint versi | Layanan dapat dipantau dan diverifikasi | Should | FR-K-01..02 | Selesai |
| BR-13 | Mengirim notifikasi kepada pemilik saat ada pesan masuk baru | Waktu respons lebih cepat | Should | FR-H-05 | Belum ada |
| BR-14 | Menyediakan pengelolaan akun mandiri bagi pemilik: ubah kata sandi dan prosedur pemulihan akses | Keberlanjutan operasional bila kredensial bermasalah | Should | FR-A-08 | Belum ada |
| BR-15 | Melindungi data pribadi pengunjung pada pesan masuk: hanya admin yang dapat mengakses, kebijakan retensi ditetapkan, tidak dicatat di log | Kepercayaan pengunjung dan kepatuhan privasi | Must | FR-H-06, NFR-08 | Sebagian (belum ada kebijakan retensi) |
| BR-16 | Menyediakan ringkasan operasional untuk pengambilan keputusan: jumlah konten dan pesan per status | Pemilik mengetahui apa yang perlu ditindaklanjuti | Could | FR-J-05 | Belum ada |

---

## 7. Aturan Bisnis

| ID | Aturan bisnis |
|---|---|
| BR-R-01 | **Pemilik tunggal.** Hanya ada satu akun administrator; tidak ada pendaftaran publik; tidak ada pemisahan data antarpengguna (kecuali profil yang terikat ke akun pengguna). |
| BR-R-02 | **Kontrol akses.** Semua operasi tulis atas konten dan pesan wajib melalui autentikasi. Halaman publik bersifat baca-saja. |
| BR-R-03 | **Publikasi kontak.** Hanya kontak berstatus aktif dan belum dihapus yang ditampilkan; urut `display_order` menaik lalu waktu dibuat menurun; `display_order` tidak boleh negatif. |
| BR-R-04 | **Publikasi proyek.** Proyek bertanda unggulan diprioritaskan pada tampilan unggulan; seluruh proyek yang belum dihapus dapat diakses lewat daftar dan detail slug. |
| BR-R-05 | **Penghapusan lunak.** Setiap konten dan pesan yang dihapus administrator di-soft-delete: tidak tampil di publik, tetapi tetap tersimpan untuk pemulihan. |
| BR-R-06 | **Media kontak.** Ikon wajib saat membuat kontak baru, harus berupa gambar ≤ 2 MB. Penggantian ikon menghapus ikon lama setelah pembaruan sukses. Penghapusan kontak menghapus ikonnya. Kegagalan simpan tidak boleh menyisakan berkas baru. |
| BR-R-07 | **Keunikan.** Email pengguna, nama kategori keterampilan, nama tool, dan slug proyek harus unik. |
| BR-R-08 | **Relasi data.** Pengalaman dapat menaungi banyak proyek; proyek boleh tanpa pengalaman. Menghapus pengalaman tidak menghapus proyek (kaitan dikosongkan). Menghapus proyek menghapus tautan, gambar, dan relasi tools-nya. Menghapus kategori menghapus tools-nya. Menghapus pengguna menghapus profilnya. |
| BR-R-09 | **Siklus status pesan.** Status sah: `unread`, `read`, `replied`, `archived`. Status awal `unread`. Hanya administrator yang dapat mengubah status. |
| BR-R-10 | **Keamanan login.** Email tidak peka huruf besar/kecil. Maksimal 5 percobaan gagal per menit untuk pasangan email + alamat IP; percobaan berikutnya ditolak; login sukses mereset penghitung; opsi "ingat saya" tersedia. |
| BR-R-11 | **Field wajib.** Field wajib tiap entitas harus terisi sebelum disimpan (misalnya: nama dan URL kontak, judul dan slug proyek, nama dan URL ikon tool, institusi dan gelar pendidikan, nama dan organisasi sertifikat, nama/email/isi pesan). |
| BR-R-12 | **Privasi pesan.** Nama dan email pengirim pesan hanya dapat dilihat administrator; tidak ditampilkan di halaman publik dan tidak dicatat di log. |
| BR-R-13 | **Bahasa konten.** Bahasa utama konten adalah Indonesia (usulan; menunggu keputusan Q-01). |
| BR-R-14 | **Gambar utama proyek.** Diusulkan maksimal satu gambar utama (`is_cover`) per proyek (menunggu keputusan PRD Q-03 dan Q-10). |

---

## 8. Proses Bisnis

### 8.1 Mengelola dan menerbitkan konten (target)

1. Pemilik login melalui `/auth/login`.
2. Pemilik memilih modul konten: profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, atau kontak.
3. Pemilik menambah atau mengubah entri, termasuk mengunggah ikon/gambar bila relevan.
4. Sistem memvalidasi dan menyimpan; perubahan langsung tampil di situs publik.

**Kondisi saat ini:** langkah 3–4 baru berfungsi untuk kontak (backend); modul konten lain baru tersedia pada lapisan data.

### 8.2 Pengunjung menjelajah portofolio (target)

1. Pengunjung membuka beranda.
2. Pengunjung membaca profil, pengalaman, proyek unggulan, keterampilan, pendidikan, sertifikasi, dan kontak.
3. Pengunjung membuka detail proyek melalui slug.
4. Pengunjung menekan tautan kontak atau mengisi formulir pesan.

**Kondisi saat ini:** beranda masih halaman sambutan; seksi belum tersedia.

### 8.3 Menindaklanjuti pesan masuk (target)

1. Pengunjung mengirim pesan; tersimpan dengan status `unread`.
2. Administrator membuka kotak masuk dan membaca pesan (`read`).
3. Administrator membalas di luar sistem (pada rilis awal), lalu menandai `replied`.
4. Pesan yang selesai diarsipkan (`archived`).

**Kondisi saat ini:** struktur data tersedia; formulir, kotak masuk, dan pengubahan status belum ada.

### 8.4 Mengelola ikon kontak (berjalan untuk backend)

- **Tambah:** ikon wajib diunggah → tersimpan di penyimpanan objek → URL publik tampil pada kontak.
- **Ganti:** unggah ikon baru → perbarui data → hapus ikon lama.
- **Hapus:** hapus lunak data → hapus objek ikon.

---

## 9. Kebutuhan Informasi dan Data Bisnis

| Entitas bisnis | Informasi utama | Klasifikasi | Pemilik data | Siklus hidup |
|---|---|---|---|---|
| Profil | Headline, narasi tentang, lokasi, avatar | Publik | Pemilik | Dibuat sekali, diperbarui berkala |
| Pengalaman | Perusahaan, jabatan, jenis kerja, periode, uraian | Publik | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Proyek | Judul, slug, ringkasan, uraian, periode, unggulan | Publik | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Tautan proyek | Label, URL | Publik | Pemilik | Mengikuti proyek |
| Gambar proyek | URL gambar, keterangan, penanda cover, urutan | Publik | Pemilik | Mengikuti proyek |
| Kategori keterampilan | Nama, urutan tampil | Publik | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Tool | Nama, ikon, kategori | Publik | Pemilik | Mengikuti kategori |
| Pendidikan | Institusi, gelar, bidang, periode, IPK, uraian | Publik | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Sertifikasi | Nama, penerbit, tanggal, ID/URL kredensial, lencana | Publik | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Kontak | Platform, nama pengguna, URL, ikon, status aktif, urutan | Publik bila aktif | Pemilik | Ditambah/diperbarui/dihapus lunak |
| Pesan masuk (inquiry) | Nama, email, subjek, isi pesan, status | Rahasia (hanya admin) | Pemilik | Masuk → dibaca → dibalas → diarsipkan |
| Akun administrator | Nama, email, kredensial | Rahasia | Pemilik | Dikelola pemilik |

**Catatan tata kelola data:**

- Seluruh data dimiliki pemilik tunggal; tidak ada pemisahan data antarpengguna.
- Klasifikasi **Publik** berarti boleh ditampilkan di situs; **Rahasia** berarti hanya dapat diakses administrator terautentikasi.
- Retensi data pesan masuk dan mekanisme penghapusannya belum ditetapkan (lihat Q-06 pada PRD).

---

## 10. Metrik Keberhasilan

Sistem belum memiliki modul analitik atau pengukuran kunjungan. Karena itu seluruh angka target di bawah ini adalah **usulan** yang perlu disetujui pemilik dan diukur setelah MVP berjalan.

| ID | Indikator | Definisi | Target (usulan) | Sumber data |
|---|---|---|---|---|
| KPI-01 | Kelengkapan konten inti | Persentase seksi konten wajib yang terisi saat rilis MVP (profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, kontak) | 100% | Basis data dan daftar periksa rilis |
| KPI-02 | Kecepatan publikasi konten | Waktu median dari login hingga perubahan tampil di publik | < 10 menit, tanpa deploy | Pengamatan pemilik, catatan aplikasi |
| KPI-03 | Pelacakan pesan masuk | Persentase pesan yang tercatat dan mencapai status akhir (`replied`/`archived`) | ≥ 90% dalam 30 hari | Tabel `inquiries` |
| KPI-04 | Waktu respons pesan | Waktu dari pesan dibuat hingga status `replied` | ≤ 2 hari kerja untuk 90% pesan | Tabel `inquiries` |
| KPI-05 | Ketersediaan layanan | Rasio pemeriksaan health check `/up` yang sukses per bulan | ≥ 99,5% | Pemantauan `/up` |
| KPI-06 | Kinerja halaman publik | Persentil ke-95 waktu respons server halaman publik | < 500 ms | Pengukuran setelah MVP |
| KPI-07 | Keamanan akses | Rute manajemen di balik autentikasi; akses anonim yang berhasil | 100% rute admin terlindungi; 0 akses anonim | Audit rute dan tes |
| KPI-08 | Konversi minat | Jumlah pesan masuk dibagi jumlah kunjungan unik per bulan | Baseline ditetapkan setelah data tersedia | Belum ada modul pengukuran |

---

## 11. Asumsi, Kendala, dan Dependensi

### 11.1 Asumsi

- **A-01** — Pemilik adalah satu-satunya administrator dan penulis konten.
- **A-02** — Pengunjung bersifat anonim; tidak ada login pengunjung.
- **A-03** — Konten dan keakuratan kredensial menjadi tanggung jawab pemilik.
- **A-04** — Penyimpanan objek RustFS tersedia dan URL publiknya dapat diakses.
- **A-05** — Pesan masuk ditindaklanjuti di luar aplikasi (misalnya email) pada rilis awal.
- **A-06** — Beranda publik berupa satu halaman dengan seksi ber-anchor dan halaman detail proyek.
- **A-07** — Kebutuhan bisnis diturunkan dari model data dan kode; perlu dikonfirmasi pemilik.
- **A-08** — Tidak ada kebutuhan multi-bahasa pada MVP.

### 11.2 Kendala

- **Teknis:** Laravel for Rust 0.4, Inertia v3, Svelte 5, Tailwind CSS v4, Vite Plus; skema single-tenant; ikon kontak wajib melalui RustFS; build frontend memerlukan Node; basis data melalui konfigurasi lingkungan.
- **Organisasi:** pemilik merangkap Product Owner, administrator, penulis konten, dan penindak lanjut pesan sehingga kapasitas waktu terbatas.
- **Konten:** seluruh materi berasal dari pemilik; belum ada proses editorial formal.
- **Anggaran dan linimasa:** belum ditetapkan dalam dokumen ini dan perlu diputuskan pemilik.

### 11.3 Dependensi

- Layanan hosting, basis data, dan RustFS.
- Opsional: penyedia email untuk notifikasi, Redis/antrian, Sentry.
- Domain, DNS, dan TLS untuk akses publik.
- Dokumentasi Laravel for Rust versi terpasang sebagai rujukan perilaku framework.
- Frontend aktual memakai Svelte 5, berbeda dari `AGENTS.md` yang menyebut React; dokumentasi internal perlu diperbarui.

---

## 12. Risiko dan Mitigasi

| ID | Risiko | Kategori | Dampak | Kemungkinan | Mitigasi | Pemilik risiko |
|---|---|---|---|---|---|---|
| R-01 | Modul konten utama masih pada tahap model sehingga MVP tertunda | Proyek | Tinggi | Sedang–tinggi | Rencana rilis bertahap (PRD §13), definisi selesai per modul, tes per modul | Pemilik dan developer |
| R-02 | Ketidakcocokan rute dengan tes (`/contact` vs `/contacts`, `/api/version` vs `/api/v1/version`) membuat regresi tidak terdeteksi | Teknis | Sedang | Sedang | Selaraskan rute dan tes; jalankan tes di CI | Developer |
| R-03 | Gangguan RustFS membuat ikon gagal dimuat atau unggahan gagal | Operasional | Sedang | Sedang | Pemantauan, backup bucket, URL publik andal, penanganan kegagalan unggah | Developer dan operasi |
| R-04 | Kebocoran data pribadi pengirim pesan | Keamanan dan privasi | Tinggi | Rendah | Akses admin saja, HTTPS, tidak mencatat isi pesan di log, kebijakan retensi, rate limit | Pemilik |
| R-05 | Konfigurasi produksi tidak aman (CORS terbuka, mode debug aktif) | Keamanan | Tinggi | Sedang | Daftar periksa hardening sebelum rilis: batasi origin, `APP_DEBUG=false`, rotasi rahasia | Developer |
| R-06 | Kehilangan akses akun administrator tunggal | Operasional | Tinggi | Rendah | BR-14 (ubah kata sandi dan pemulihan), prosedur terdokumentasi, penyimpanan kredensial yang aman | Pemilik |
| R-07 | Konten tidak akurat atau usang menurunkan kredibilitas | Bisnis | Sedang | Sedang | Tinjauan konten berkala, penanda tanggal pembaruan, prosedur konten | Pemilik |
| R-08 | Ketidakselarasan skema (misalnya `avatar_url` belum ada di migrasi) atau keputusan gambar proyek belum ditetapkan | Teknis | Sedang | Sedang | Tutup temuan D-01 sampai D-03 (PRD §9.4) sebelum modul terkait dibangun | Developer |
| R-09 | KPI tidak terukur karena tidak ada pengukuran kunjungan | Bisnis | Rendah–sedang | Tinggi | Tetapkan pengukuran sederhana sebelum atau saat MVP | Pemilik |
| R-10 | Ketergantungan pada teknologi niche (Laravel for Rust 0.4) dan dokumentasi internal yang tidak sinkron | Teknis | Sedang | Sedang | Ikuti dokumentasi versi terpasang, perbarui `AGENTS.md`, kunci versi di lockfile | Developer |

---

## 13. Tata Kelola dan Kendali Perubahan

| Versi | Tanggal | Perubahan | Status | Peninjau |
|---|---|---|---|---|
| 1.0 | 26 Desember 2026 | Draf awal disusun dari analisis model data dan kode sumber | Draf | Pemilik produk — belum ditinjau |

- Perubahan kebutuhan bisnis dicatat sebagai versi baru dokumen ini dan ditautkan ke PRD.
- Persetujuan formal belum ada; dokumen berstatus draf sampai pemilik produk meninjau dan menyetujuinya.
- Keputusan atas pertanyaan terbuka (PRD §14) dicatat pada versi berikutnya.

---

## 14. Glosarium

| Istilah | Arti |
|---|---|
| Portofolio V2 | Produk situs portofolio pribadi yang dibahas dalam dokumen ini |
| Inquiry | Pesan masuk dari pengunjung melalui formulir kontak |
| Proyek unggulan | Proyek yang ditandai untuk ditampilkan lebih dahulu di beranda |
| Kredensial | Bukti kualifikasi: pendidikan, sertifikasi, tautan verifikasi |
| Tool | Teknologi atau perkakas dalam katalog keterampilan |
| Soft delete | Penghapusan lunak; data ditandai terhapus tetapi tetap tersimpan |
| RustFS | Layanan penyimpanan objek untuk ikon dan media |
| MVP | Minimum Viable Product; rilis minimum yang layak |
| MoSCoW | Skema prioritas Must / Should / Could / Won't |
| BR / BR-R / BO / KPI | Business Requirement / Aturan Bisnis / Tujuan Bisnis / Indikator Kinerja |
