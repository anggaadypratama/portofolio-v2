# Product Requirements Document (PRD)

## Portofolio V2 — Situs Portofolio Pribadi

| Item | Keterangan |
|---|---|
| Nama produk | Portofolio V2 (`personal-web`) |
| Jenis produk | Situs portofolio pribadi + area administrasi |
| Versi dokumen | 1.0 — Draf |
| Tanggal | 26 Desember 2026 |
| Status | Draf; menunggu peninjauan pemilik produk |
| Pemilik produk | Pemilik portofolio (satu-satunya administrator) |
| Dokumen terkait | [BRD](./BRD.md) |
| Basis penyusunan | Kode sumber: `src/models/`, `database/migrations/`, `src/routes/`, `src/http/handlers/`, `src/actions/`, `src/domain/`, `src/app.rs`, `resources/js/`, `tests/` |

> **Cara membaca status.** Status implementasi diverifikasi terhadap kode per 26 Desember 2026:
> **Selesai** = model, migrasi, handler, rute, dan/atau UI yang relevan tersedia; **Sebagian** = sebagian lapisan tersedia;
> **Model saja** = model dan migrasi tersedia, tetapi handler, rute, dan UI belum; **Belum ada** = belum dimulai.
> Seluruh kebutuhan yang berstatus selain **Selesai** merupakan kebutuhan yang belum terpenuhi.

---

## 1. Ringkasan Eksekutif

Portofolio V2 adalah aplikasi web portofolio pribadi yang dibangun dengan Laravel for Rust (0.4), Inertia v3, Svelte 5, TypeScript, Tailwind CSS v4, dan Vite Plus. Tujuannya adalah menjadi satu sumber resmi untuk identitas profesional pemilik — profil, pengalaman kerja, proyek, keterampilan, pendidikan, sertifikasi, dan kanal kontak — sekaligus menerima pesan masuk (inquiry) dari pengunjung dan menyediakan area administrasi bagi pemilik untuk mengelola semuanya.

Lapisan data sudah lengkap: 12 model domain dan 1 tabel pivot telah didefinisikan beserta migrasinya (`users`, `profiles`, `experiences`, `skill_categories`, `tools`, `projects`, `project_tools`, `project_links`, `project_images`, `contacts`, `educations`, `certifications`, `inquiries`). Implementasi ujung-ke-ujung saat ini baru mencakup autentikasi sesi (login, pembatasan percobaan, proteksi rute) dan pengelolaan kontak beserta unggahan ikonnya. Modul lain baru tersedia pada lapisan model/migrasi; berkas handler-nya masih kosong dan belum memiliki rute maupun halaman.

Dokumen ini menetapkan kebutuhan produk yang belum terpenuhi, kriteria penerimaan, prioritas, dan status tiap modul agar pengembangan berikutnya dapat dilacak.

---

## 2. Visi, Tujuan, dan Prinsip Produk

**Visi:** situs portofolio yang meyakinkan, cepat, dan mudah diperbarui sendiri oleh pemiliknya.

**Tujuan produk:**

- **G-01** — Memaparkan identitas dan kredensial profesional pemilik secara terstruktur dan meyakinkan.
- **G-02** — Menampilkan bukti karya (proyek, tautan, gambar, teknologi) dengan konteks yang jelas.
- **G-03** — Memudahkan pengunjung menghubungi pemilik lewat kontak yang terkelola dan formulir pesan.
- **G-04** — Memungkinkan pemilik mengubah seluruh konten tanpa mengubah kode atau melakukan deploy ulang.
- **G-05** — Menyediakan pengelolaan pesan masuk yang terlacak statusnya.
- **G-06** — Menjaga sistem tetap ringan: satu administrator, satu aplikasi, media di penyimpanan objek.

**Prinsip produk:**

- **P-01** — Konten publik harus selalu dapat dikelola pemilik; tidak ada konten yang "tertanam" di kode.
- **P-02** — Satu administrator; tidak dibuka pendaftaran publik.
- **P-03** — Penghapusan konten bersifat lunak (dapat dipulihkan) dan membersihkan media terkait.
- **P-04** — Proyek adalah unit utama bukti karya; proyek dapat diperkaya tautan, gambar, dan teknologi.
- **P-05** — Konsistensi pola antarmodul mengikuti konvensi CRUD aplikasi (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`).

---

## 3. Pengguna dan Persona

| Persona | Deskripsi | Kebutuhan utama | Tugas kunci |
|---|---|---|---|
| Perekrut / Hiring Manager | Mengunjungi situs dari tautan lamaran atau pencarian | Bukti pengalaman dan keterampilan yang cepat dipindai; proyek relevan; tautan kredensial | Melihat beranda, pengalaman, proyek, keterampilan, sertifikasi, lalu menghubungi |
| Klien / Calon Kolaborator | Menilai kemampuan pemilik untuk proyek atau kerja sama | Studi kasus proyek (gambaran, hasil, tautan) dan kontak yang jelas | Membuka daftar proyek, membaca detail proyek, mengirim pesan |
| Pengunjung Umum | Datang dari referensi atau mesin pencari | Profil singkat, lokasi, tautan sosial | Menjelajah beranda, mengikuti tautan kontak |
| Pemilik / Administrator | Satu-satunya pengguna terautentikasi | Mengelola semua konten dan pesan dengan cepat tanpa bantuan teknis | Login, CRUD konten, mengunggah ikon, meninjau dan memperbarui status pesan |

Batasan: tidak ada pendaftaran publik; akun administrator dibuat melalui seeder/provisioning (`database/seeders/mod.rs`).

---

## 4. Ruang Lingkup

### 4.1 Dalam lingkup (MVP)

| Area | Cakupan |
|---|---|
| Situs publik | Beranda portofolio dengan seksi profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, kontak, dan formulir pesan; halaman detail proyek per slug |
| Autentikasi | Login sesi, "ingat saya", batas percobaan login, proteksi rute, logout |
| Administrasi konten | CRUD profil, pengalaman, proyek (beserta tautan, gambar, tools), kategori keterampilan, tools, pendidikan, sertifikasi, kontak |
| Pesan masuk | Formulir publik, kotak masuk admin, siklus status pesan |
| Media | Unggah ikon kontak ke RustFS, penggantian, pembersihan |
| Platform | Health check, endpoint versi, halaman error Inertia, konfigurasi CORS dan Sentry opsional |
| Kualitas | Tes fitur untuk modul yang diimplementasikan; build dan typecheck frontend |

### 4.2 Di luar lingkup

- Multi-pengguna dan multi-portofolio (multi-tenant).
- Pendaftaran publik, login sosial (OAuth), MFA.
- Blog/artikel, komentar, fitur komunitas, e-commerce, pembayaran, pemesanan.
- Aplikasi seluler native.
- Dasbor analitik kunjungan mendalam (hanya metrik dasar yang disepakati).
- Konten multi-bahasa (i18n) pada MVP.
- ATS/portal rekrutmen dan manajemen proyek klien.

---

## 5. Status Implementasi Saat Ini

| Modul | Model & migrasi | Handler / rute | UI Inertia | Tes | Status keseluruhan |
|---|---|---|---|---|---|
| Autentikasi | `users`, `sessions` — ada | `auth::login::show/store`, `/auth/login` — ada | `auth/login.svelte` — ada | `tests/auth.rs` — ada | **Selesai** (tanpa logout) |
| Kontak | `contacts` + `icon_path` — ada | `person::contact::store/update/destroy`, `/contact` — ada; `show()` ada tetapi tidak dirutekan | Belum ada | `tests/contacts.rs`, `tests/contacts_rustfs.rs` — ada | **Sebagian** (backend berjalan; UI dan tampilan publik belum) |
| Profil | `profiles` — ada | `person/profile.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Pengalaman | `experiences` — ada | `works/experience.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Proyek (tautan, gambar, tools) | `projects`, `project_links`, `project_images`, `project_tools` — ada | `works/project.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Kategori keterampilan | `skill_categories` — ada | `practice/skills/category.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Tools | `tools` — ada | `practice/skills/tool.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Pendidikan | `educations` — ada | `practice/education.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Sertifikasi | `certifications` — ada | `practice/certification.rs` kosong | Belum ada | Belum ada | **Model saja** |
| Inquiry / pesan masuk | `inquiries` — ada | folder `handlers/inbox/` kosong | Belum ada | Belum ada | **Model saja** |
| Situs publik | — | `welcome::show` (`/`) | `Welcome.svelte` masih halaman sambutan bawaan dengan prop uji `test` | `tests/welcome.rs` — ada | **Placeholder** |
| Halaman error Inertia | — | `HandleInertiaRequests::error_page` → `Error` | `Error.svelte` — ada | — | **Sebagian** |
| Platform (health, versi, storage) | migrasi `sessions`, `cache`, `jobs` — ada | `/up`, `/api/v1/version`, disk `rustfs` | — | `tests/api.rs` — ada | **Selesai** |

> Bukti: `src/routes/web.rs`, `src/http/handlers/`, `src/actions/`, `src/config/filesystems.rs`, `src/app.rs`.

---

## 6. Arsitektur Informasi & Navigasi

### 6.1 Peta situs publik (target)

```text
/                         Beranda portofolio
├── #profil               Ringkasan profil (nama, headline, about, lokasi, avatar)
├── #pengalaman           Riwayat pengalaman kerja
├── #proyek               Proyek unggulan + daftar proyek
│   └── /projects/{slug}  Detail proyek
├── #keterampilan         Kategori keterampilan & tools
├── #pendidikan           Pendidikan
├── #sertifikasi          Sertifikasi
├── #kontak               Tautan kontak aktif
└── #pesan                Formulir pesan masuk
/auth/login               Halaman login (hanya tamu)
```

### 6.2 Peta area admin (target, usulan penamaan)

```text
/auth/login               Login
/admin                    Dasbor ringkas
├── /profile              Kelola profil
├── /experiences          CRUD pengalaman
├── /projects             CRUD proyek, tautan, gambar, tools
├── /skills/categories    CRUD kategori keterampilan
├── /skills/tools         CRUD tools
├── /educations           CRUD pendidikan
├── /certifications       CRUD sertifikasi
├── /contacts             CRUD kontak
└── /inquiries            Kotak masuk pesan
```

> Rute admin di atas adalah usulan penamaan. Rute yang sudah terdaftar saat ini hanya `/auth/login` dan `/contact` (lihat Bagian 10).

---

## 7. Kebutuhan Fungsional

Prioritas: **Must** (wajib MVP), **Should** (penting, dapat menyusul), **Could** (opsional).

### 7.1 FR-A — Autentikasi & Kontrol Akses

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-A-01 | Tampilkan halaman login hanya untuk tamu; pengguna yang sudah login dialihkan | Must | Selesai | `GET /auth/login` → komponen Inertia `auth/login`; pengguna terautentikasi tidak melihat halaman login (`RedirectIfAuthenticated`) |
| FR-A-02 | Login email + kata sandi + "ingat saya" | Must | Selesai | Email terdaftar dan kata sandi benar → terautentikasi, redirect ke halaman yang dituju (default `/`); email dinormalisasi ke huruf kecil |
| FR-A-03 | Tolak kredensial salah dengan pesan kesalahan pada error bag `login` | Must | Selesai | Redirect kembali; `errors.email` terisi; pengguna tetap tamu (`tests/auth.rs`) |
| FR-A-04 | Batasi percobaan login | Must | Selesai | Maksimal 5 percobaan gagal per menit untuk pasangan email + IP; percobaan berikutnya ditolak; penghitung dihapus setelah login sukses (`MAX_LOGIN_ATTEMPTS = 5`, kunci `login:{email}\|{ip}`) |
| FR-A-05 | Lindungi seluruh rute manajemen | Must | Sebagian | Setiap rute non-publik berada di grup middleware `Authenticate`; tamu dialihkan ke login. Saat ini diterapkan pada `/contact`; rute modul lain belum ada |
| FR-A-06 | Tidak ada pendaftaran publik; akun administrator tunggal via seeder | Must | Selesai | Tidak ada rute registrasi; seeder membuat satu `User` |
| FR-A-07 | Logout | Must | Belum ada | Menghapus sesi, redirect ke beranda atau login; tersedia di navigasi admin |
| FR-A-08 | Ubah kata sandi dan pemulihan akses admin | Should | Belum ada | Administrator dapat mengganti kata sandi setelah login; tersedia prosedur pemulihan (reset) |

### 7.2 FR-B — Profil

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-B-01 | Kelola profil pemilik (satu profil per pengguna) | Must | Model saja | Field: `headline` (wajib), `about` (wajib), `location` (wajib), `avatar_url`; relasi 1:1 ke `User` (unik, cascade); hanya admin yang dapat mengubah |
| FR-B-02 | Tampilkan profil di beranda publik | Must | Belum ada | Nama akun, headline, about, lokasi, dan avatar tampil di seksi `#profil`; avatar menangani URL kosong/rusak dengan baik |
| FR-B-03 | Unggah avatar berkas (bila diperlukan) | Could | Belum ada | Membutuhkan kolom penyimpanan path dan kebijakan berkas (lihat Q-04); saat ini `avatar_url` berupa URL |

### 7.3 FR-C — Pengalaman Kerja

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-C-01 | CRUD pengalaman kerja | Must | Model saja | Field: `company_name`, `role_title`, `employment_type`, `start_date`, `end_date` (opsional untuk posisi berjalan), `description`; validasi field wajib dan tanggal |
| FR-C-02 | Kaitkan proyek ke pengalaman | Must | Model saja | Proyek dapat memilih pengalaman (opsional); pengalaman menampilkan proyek terkait (`has_many`) |
| FR-C-03 | Tampilkan riwayat pengalaman di publik | Must | Belum ada | Urut tanggal mulai terbaru lebih dulu (usulan); proyek terkait ditautkan ke detail proyek |

### 7.4 FR-D — Proyek

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-D-01 | CRUD proyek inti | Must | Model saja | Field: `title`, `slug` (unik), `overview`, `description`, `start_date`, `end_date` (opsional), `is_featured` (default `false`), `experience_id` (opsional); slug menjadi route key |
| FR-D-02 | Kelola tools proyek (banyak-ke-banyak) | Must | Model saja | Pilih satu atau lebih `Tool`; relasi tersimpan di `project_tools`; penghapusan proyek/tool membersihkan pivot (cascade) |
| FR-D-03 | Kelola tautan proyek | Must | Model saja | Daftar `label` + `url` per proyek; validasi URL; tautan tampil di detail proyek |
| FR-D-04 | Kelola gambar proyek | Must | Model saja | `image_url` (wajib), `caption` (opsional), `is_cover` (default `false`), `display_order` (default `0`); tampil di galeri terurut |
| FR-D-05 | Tandai proyek unggulan | Must | Model saja | `is_featured` dapat diubah admin; beranda menampilkan proyek unggulan lebih dulu |
| FR-D-06 | Daftar proyek publik | Must | Belum ada | Menampilkan proyek (unggulan dahulu); proyek terhapus tidak tampil |
| FR-D-07 | Detail proyek publik per slug | Must | Belum ada | `GET /projects/{slug}`; menampilkan seluruh field, tools, tautan, galeri; slug tidak dikenal → 404 |
| FR-D-08 | Aturan gambar utama (cover) | Should | Belum ada | Ditetapkan apakah maksimal satu gambar `is_cover` per proyek (belum ada batasan di skema; lihat Q-03 dan Q-10) |
| FR-D-09 | Unggah gambar proyek ke penyimpanan objek | Could | Belum ada | Memerlukan kolom path objek (pola seperti `contacts.icon_path`) dan pembersihan saat ganti/hapus (lihat Q-03) |

### 7.5 FR-E — Keterampilan & Tools

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-E-01 | CRUD kategori keterampilan | Must | Model saja | `name` unik, `display_order` (default `0`, ≥ 0); urut berdasarkan `display_order` lalu waktu dibuat |
| FR-E-02 | CRUD tools | Must | Model saja | `name` unik, `icon_url` (wajib), `category_id` (wajib, cascade saat kategori dihapus) |
| FR-E-03 | Tampilkan keterampilan di publik per kategori | Must | Belum ada | Seksi `#keterampilan` mengelompokkan tools per kategori sesuai urutan; ikon tools tampil |
| FR-E-04 | Kaitkan tools ke proyek | Should | Model saja | Relasi banyak-ke-banyak tersedia; digunakan untuk menampilkan teknologi yang dipakai pada proyek |

### 7.6 FR-F — Pendidikan & Sertifikasi

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-F-01 | CRUD pendidikan | Must | Model saja | `institution_name`, `degree`, `field_of_study`, `start_date`, `end_date` (opsional untuk studi berjalan), `gpa` (opsional), `description` (opsional) |
| FR-F-02 | CRUD sertifikasi | Must | Model saja | `name`, `issuing_organization`, `issue_date`, `expiration_date` (opsional), `credential_id`, `credential_url`, `badge_url` (opsional); tautan kredensial dapat diklik di publik |
| FR-F-03 | Tampilkan pendidikan dan sertifikasi di publik | Must | Belum ada | Seksi `#pendidikan` dan `#sertifikasi`; urut tanggal terbaru lebih dulu (usulan) |

### 7.7 FR-G — Kontak

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-G-01 | Tambah kontak (terautentikasi) | Must | **Selesai** | `username` (wajib, ≤ 255), `platform` (wajib, ≤ 255), `url` (wajib, URL valid), `icon` (wajib, gambar, ≤ 2048 KB), `is_active` (opsional, default `true`), `display_order` (opsional, ≥ 0, default `0`); ikon tersimpan di RustFS `files/contacts/`; `icon_url` dan `icon_path` terisi |
| FR-G-02 | Ubah kontak | Must | **Selesai** | Field sama dengan FR-G-01 tetapi `icon` opsional; tanpa ikon baru, ikon lama dipertahankan; dengan ikon baru, ikon lama dihapus setelah pembaruan sukses |
| FR-G-03 | Hapus kontak | Must | **Selesai** | Penghapusan lunak (`deleted_at` terisi); objek ikon dihapus dari RustFS (kegagalan hapus storage tidak menggagalkan operasi) |
| FR-G-04 | Daftar kontak untuk admin | Must | Sebagian | Query sudah ada di `contact::show()` (filter `deleted_at` null; urut `display_order` menaik, `created_at` menurun), tetapi belum dirutekan, belum mengembalikan respons, dan belum ada UI |
| FR-G-05 | Tampilkan kontak publik | Must | Belum ada | Hanya kontak `is_active = true` dan belum dihapus; urut `display_order` menaik lalu `created_at` menurun; ikon tampil |
| FR-G-06 | Ketahanan unggah ikon | Must | **Selesai** | Nama berkas `{platform-slug}-{username-slug}-{8-char-random}.{ext}` di `files/contacts/`; bila penyimpanan basis data gagal, berkas yang baru diunggah dihapus (tidak menyisakan berkas yatim) |
| FR-G-07 | Respons handler dan UI admin kontak | Must | Belum ada | Handler saat ini mengembalikan `Ok(())`; perlu respons yang sesuai (redirect/Inertia) dan halaman daftar/form kontak |

### 7.8 FR-H — Inquiry (Pesan Masuk)

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-H-01 | Formulir pesan publik | Must | Model saja | Pengunjung mengirim `sender_name` (wajib), `sender_email` (wajib, email valid), `subject` (opsional), `message` (wajib); tersimpan dengan status default `unread`; umpan balik sukses/gagal di UI |
| FR-H-02 | Perlindungan spam | Should | Belum ada | Rate limit per IP/email (usulan, misalnya 3 pesan per 10 menit) dan/atau honeypot; permintaan berlebih ditolak dengan pesan yang ramah |
| FR-H-03 | Kotak masuk admin | Must | Belum ada | Daftar inquiry dengan pengirim, subjek, status, waktu; filter per status; detail pesan; hanya admin |
| FR-H-04 | Siklus status inquiry | Must | Model saja | Status sah: `unread` → `read` → `replied` → `archived` (enum `InquiryStatus`); admin dapat mengubah status; status awal `unread` |
| FR-H-05 | Notifikasi inquiry baru | Should | Belum ada | Pemberitahuan ke pemilik saat inquiry dibuat (kanal ditentukan; lihat Q-05); kegagalan notifikasi tidak membatalkan penyimpanan inquiry |
| FR-H-06 | Tindak lanjut dan retensi data pribadi | Must | Belum ada | Data pengirim hanya terlihat admin; kebijakan retensi/penghapusan ditetapkan (Q-06); isi pesan tidak dicatat di log |

### 7.9 FR-I — Situs Publik

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-I-01 | Beranda portofolio | Must | Placeholder | Menggantikan halaman sambutan saat ini dengan seksi profil, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, kontak, dan formulir pesan; data berasal dari basis data (bukan prop uji) |
| FR-I-02 | Halaman detail proyek | Must | Belum ada | `/projects/{slug}`; judul halaman sesuai proyek; proyek tidak ada → 404 |
| FR-I-03 | Desain responsif dan mode gelap | Must | Sebagian | Layout berfungsi di ponsel, tablet, desktop; dukungan mode gelap mengikuti pola halaman login dan sambutan yang sudah ada |
| FR-I-04 | SEO dasar | Should | Belum ada | `title` dan meta description per halaman; Open Graph untuk beranda dan proyek; URL slug stabil; opsional sitemap dan robots.txt |
| FR-I-05 | Halaman error Inertia | Should | Sebagian | `error_page` sudah memetakan ke komponen `Error`; `Error.svelte` tersedia; pastikan 404/500 tampil konsisten |
| FR-I-06 | Performa publik | Should | Sebagian | Aset dibangun via Vite Plus; SSR opsional (`npm run build:ssr`); target p95 ditetapkan bersama pemilik (lihat NFR-01) |

### 7.10 FR-J — Antarmuka Administrasi

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-J-01 | Kerangka area admin | Must | Belum ada | Layout admin dengan navigasi ke semua modul, identitas admin, tombol logout; seluruh halaman memakai middleware `Authenticate` |
| FR-J-02 | Formulir CRUD dengan penanganan kesalahan | Must | Belum ada | Setiap formulir menampilkan kesalahan validasi per field (pola error bag seperti `login.svelte`), status memproses, dan konfirmasi sukses |
| FR-J-03 | Unggah dan pratinjau gambar | Must | Belum ada | Ikon kontak (sudah didukung backend) dan media lain yang disepakati; pratinjau sebelum unggah; batas ukuran ditampilkan |
| FR-J-04 | Pengurutan konten | Should | Belum ada | `display_order` dapat diatur untuk kontak, kategori keterampilan, dan gambar proyek |
| FR-J-05 | Dasbor ringkas | Could | Belum ada | Ringkasan jumlah konten dan inquiry per status; pintasan ke modul |

### 7.11 FR-K — Platform & Integrasi

| ID | Kebutuhan | Prioritas | Status | Kriteria penerimaan utama |
|---|---|---|---|---|
| FR-K-01 | Health check | Should | Selesai | `GET /up` → 200 saat aplikasi berjalan; 503 bila gagal boot (`routing.health("/up")`) |
| FR-K-02 | Endpoint versi API | Should | Selesai | `GET /api/v1/version` → JSON `{ "laravel": "<versi>" }` (`api_prefix("/api/v1")` pada `src/app.rs`) |
| FR-K-03 | Shared props Inertia | Must | Selesai | `name` = `config.app.name` dibagikan ke semua halaman (`HandleInertiaRequests`) |
| FR-K-04 | Disk penyimpanan RustFS | Must | Selesai | Disk `rustfs` dikonfigurasi dari env (`RUSTFS_BUCKET`, `RUSTFS_REGION`, `RUSTFS_ENDPOINT`, `RUSTFS_PUBLIC_URL`, kredensial opsional), path-style, URL publik |
| FR-K-05 | Infrastruktur antrian, cache, sesi | Should | Selesai | Tabel `sessions`, `cache`, `jobs` tersedia melalui migrasi framework; siap dipakai untuk antrian notifikasi |
| FR-K-06 | Pemantauan kesalahan (Sentry) | Could | Selesai | `SENTRY_DSN` opsional melalui `src/config/services.rs` |
| FR-K-07 | CORS API | Should | Selesai | Konfigurasi `api/*`: semua origin/metode/header saat ini; **wajib dibatasi untuk produksi** (lihat NFR-02) |
| FR-K-08 | Halaman 404 dan fallback | Must | Selesai | Fallback web → 404; fallback API → JSON 404 |

---

## 8. Kebutuhan Non-Fungsional

| ID | Kategori | Kebutuhan | Kriteria / target | Status |
|---|---|---|---|---|
| NFR-01 | Kinerja | Halaman publik cepat dimuat | Target usulan: p95 respons server < 500 ms dan LCP < 2,5 detik pada koneksi 4G; baseline diukur setelah MVP; SSR opsional | Belum diukur |
| NFR-02 | Keamanan — permukaan serangan | Akses manajemen hanya lewat autentikasi; permukaan serangan dibatasi | Semua rute admin di balik `Authenticate`; rate limit login 5/menit; validasi input ketat; unggahan hanya gambar ≤ 2 MB; CORS API dibatasi di produksi; `APP_DEBUG=false`; rahasia hanya dari env | Sebagian (CORS masih terbuka) |
| NFR-03 | Keamanan — kata sandi dan sesi | Kredensial dan sesi ditangani aman | Kata sandi di-hash framework (`PasswordHash`, `BCRYPT_ROUNDS`), sesi disimpan di basis data (`SESSION_DRIVER=database`), sesi dihapus saat logout (setelah FR-A-07) | Sebagian |
| NFR-04 | Keandalan — integritas media | Operasi unggah/ganti/hapus tidak menyisakan berkas yatim | Urutan unggah → simpan DB → hapus lama; kompensasi hapus berkas baru bila DB gagal; hapus berkas best-effort; soft delete menjaga data dapat dipulihkan | Selesai untuk kontak |
| NFR-05 | Keandalan — ketersediaan | Layanan dapat dipantau | Health check `/up`; target usulan 99,5% per bulan | Sebagian |
| NFR-06 | Keterpeliharaan | Kode terstruktur dan terverifikasi | Struktur per domain (`handlers/`, `actions/`, `domain/`, `models/`), nama CRUD standar, validasi bertipe (`ValidRequest<T>`), tes fitur per modul; `cargo clippy --all-targets`, `cargo fmt`, `bun run check`, `bun run types:check` | Sebagian |
| NFR-07 | Aksesibilitas | Formulir dan navigasi dapat digunakan semua pengguna | Label eksplisit, `aria-invalid` pada kesalahan, kontras memadai, navigasi papan tik (mengikuti pola `login.svelte`) | Sebagian |
| NFR-08 | Privasi data | Data pribadi pengunjung terlindungi | Inquiry hanya dapat diakses admin; tidak tampil publik; tidak dicatat di log; retensi ditetapkan (Q-06) | Belum ada |
| NFR-09 | Kompatibilitas | Berjalan di lingkungan yang didukung | Browser modern; Node `^22.18.0 \|\| ^24.11.0 \|\| >=26.0.0`; build aset via Vite Plus; SSR opsional | Selesai |
| NFR-10 | Observabilitas | Kegagalan dapat ditelusuri | Log `stderr` (level via `LOG_LEVEL`), tracing; Sentry opsional | Selesai |
| NFR-11 | Biaya dan kesederhanaan operasional | Operasional ringan | Satu proses aplikasi + basis data + RustFS; tanpa layanan tambahan wajib | Selesai |

---

## 9. Model Data & Skema

### 9.1 Diagram relasi (ERD)

```mermaid
erDiagram
    USERS ||--o| PROFILES : "1:1 (user_id unik)"
    EXPERIENCES ||--o{ PROJECTS : "menaungi (opsional)"
    PROJECTS ||--o{ PROJECT_LINKS : "memiliki"
    PROJECTS ||--o{ PROJECT_IMAGES : "memiliki"
    PROJECTS }o--o{ TOOLS : "project_tools"
    SKILL_CATEGORIES ||--o{ TOOLS : "mengelompokkan"
```

Entitas mandiri (tanpa relasi skema): `EDUCATIONS`, `CERTIFICATIONS`, `CONTACTS`, `INQUIRIES`.

### 9.2 Konvensi umum

- Semua tabel domain memakai UUID sebagai primary key (`id`, tipe `Uuid`).
- Semua tabel domain memiliki `created_at` dan `updated_at` (`Timestamp`) serta `deleted_at` (`Option<Timestamp>`, soft delete), kecuali tabel pivot `project_tools`.
- Tidak ada kolom `user_id` selain pada `profiles`; skema mengasumsikan pemilik tunggal (single-tenant).
- Penghapusan FK: `profiles.user_id` cascade; `tools.category_id` cascade; `projects.experience_id` null-on-delete; `project_tools`, `project_links`, `project_images` cascade.
- Keunikan: `users.email`, `profiles.user_id`, `skill_categories.name`, `tools.name`, `projects.slug`.

### 9.3 Katalog entitas

#### User — tabel `users`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `name` | `String` | tidak | Nama pengguna |
| `email` | `String` | tidak | Unik |
| `password_hash` | `PasswordHash` | tidak | Kolom kata sandi; tidak diserialisasi |
| `remember_token` | `Option<RememberToken>` | ya | Token "ingat saya"; tidak diserialisasi |
| `created_at`, `updated_at` | `Timestamp` | tidak | |
| `deleted_at` | `Option<Timestamp>` | ya | Soft delete |

Relasi: `has_one Profile`. Turunan `Authenticatable`; tersedia `UserFactory`.
Tabel framework terkait: `sessions` (`id` string PK, `user_id` uuid nullable berindeks, `ip_address` 45 nullable, `user_agent` text nullable, `payload` long text, `last_activity` timestamp berindeks), `cache`, `jobs`.

#### Profile — tabel `profiles`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `user_id` | `Uuid` | tidak | FK → `users.id`, unik, cascade on delete |
| `headline` | `String` | tidak | Tagline profesional |
| `about` | `Text` | tidak | Narasi profil |
| `location` | `String` | tidak | Lokasi |
| `avatar_url` | `String` | tidak | URL avatar — **ada di model, belum ada di migrasi** (lihat D-01) |
| `created_at`, `updated_at` | `Timestamp` | tidak | |
| `deleted_at` | `Option<Timestamp>` | ya | Soft delete |

Relasi: `belongs_to User`.

#### Experience — tabel `experiences`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `company_name` | `String` | tidak | Nama perusahaan |
| `role_title` | `String` | tidak | Jabatan |
| `employment_type` | `String` | tidak | Jenis kerja (teks bebas) |
| `start_date` | `Date` | tidak | Tanggal mulai |
| `end_date` | `Option<Date>` | ya | Kosong berarti masih berjalan |
| `description` | `Text` | tidak | Uraian |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `has_many Project`.

#### SkillCategory — tabel `skill_categories`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `name` | `String` | tidak | Unik |
| `display_order` | `i32` | tidak | Default `0` |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `has_many Tool` (foreign key `category_id`).

#### Tool — tabel `tools`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `category_id` | `Uuid` | tidak | FK → `skill_categories.id`, cascade on delete |
| `name` | `String` | tidak | Unik |
| `icon_url` | `String` | tidak | URL ikon |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `belongs_to SkillCategory`; `belongs_to_many Project` melalui `project_tools`.

#### Project — tabel `projects` (route key: `slug`)

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `experience_id` | `Option<Uuid>` | ya | FK → `experiences.id`, null on delete |
| `title` | `String` | tidak | Judul |
| `slug` | `String` | tidak | Unik; route key |
| `overview` | `String` | tidak | Ringkasan |
| `description` | `Text` | tidak | Uraian |
| `start_date` | `Date` | tidak | Tanggal mulai |
| `end_date` | `Option<Date>` | ya | Kosong berarti berjalan |
| `is_featured` | `bool` | tidak | Default `false` |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `belongs_to Experience` (opsional); `belongs_to_many Tool` (`project_tools`); `has_many ProjectLink`; `has_many ProjectImage`.

#### ProjectLink — tabel `project_links`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `project_id` | `Uuid` | tidak | FK → `projects.id`, cascade on delete |
| `label` | `String` | tidak | Label tautan |
| `url` | `String` | tidak | URL tujuan |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `belongs_to Project`.

#### ProjectImage — tabel `project_images`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `project_id` | `Uuid` | tidak | FK → `projects.id`, cascade on delete |
| `image_url` | `String` | tidak | URL gambar |
| `caption` | `Option<String>` | ya | Keterangan |
| `is_cover` | `bool` | tidak | Default `false` |
| `display_order` | `i32` | tidak | Default `0` |
| `created_at`, `updated_at`, `deleted_at` | | | |

Relasi: `belongs_to Project`. Catatan: tidak ada kolom path penyimpanan objek (lihat D-02).

#### project_tools — tabel pivot

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `project_id` | `Uuid` | tidak | FK → `projects.id`, cascade on delete |
| `tool_id` | `Uuid` | tidak | FK → `tools.id`, cascade on delete |
| Primary key gabungan | | | (`project_id`, `tool_id`) |

Tanpa timestamp dan soft delete.

#### Contact — tabel `contacts`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `platform` | `String` | tidak | Nama platform |
| `username` | `Option<String>` | ya | Nama pengguna di platform |
| `url` | `String` | tidak | URL profil |
| `icon_url` | `String` | tidak | URL publik ikon |
| `icon_path` | `Option<String>` | ya | Path objek di RustFS (migrasi `2026_12_22_000001_add_icon_path_to_contacts_table`) |
| `is_active` | `bool` | tidak | Default `true` |
| `display_order` | `i32` | tidak | Default `0` |
| `created_at`, `updated_at`, `deleted_at` | | | |

#### Education — tabel `educations`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `institution_name` | `String` | tidak | Nama institusi |
| `degree` | `String` | tidak | Gelar |
| `field_of_study` | `String` | tidak | Bidang studi |
| `start_date` | `Date` | tidak | Tanggal mulai |
| `end_date` | `Option<Date>` | ya | Kosong berarti masih berjalan |
| `gpa` | `Option<String>` | ya | IPK (teks) |
| `description` | `Option<Text>` | ya | Uraian |
| `created_at`, `updated_at`, `deleted_at` | | | |

#### Certification — tabel `certifications`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `name` | `String` | tidak | Nama sertifikasi |
| `issuing_organization` | `String` | tidak | Organisasi penerbit |
| `issue_date` | `Date` | tidak | Tanggal terbit |
| `expiration_date` | `Option<Date>` | ya | Tanggal kedaluwarsa |
| `credential_id` | `Option<String>` | ya | ID kredensial |
| `credential_url` | `Option<String>` | ya | URL verifikasi |
| `badge_url` | `Option<String>` | ya | URL lencana |
| `created_at`, `updated_at`, `deleted_at` | | | |

#### Inquiry — tabel `inquiries`

| Kolom | Tipe | Null | Aturan |
|---|---|---|---|
| `id` | `Uuid` | tidak | Primary key |
| `sender_name` | `String` | tidak | Nama pengirim |
| `sender_email` | `String` | tidak | Email pengirim |
| `subject` | `Option<String>` | ya | Subjek |
| `message` | `Text` | tidak | Isi pesan |
| `status` | `InquiryStatus` | tidak | Enum `unread` / `read` / `replied` / `archived`, default `unread` |
| `created_at`, `updated_at`, `deleted_at` | | | |

Tidak memiliki FK ke `users` dan tidak memiliki relasi ke entitas lain.

### 9.4 Ketidakselarasan skema yang perlu ditangani

| ID | Temuan | Dampak | Usulan |
|---|---|---|---|
| D-01 | `Profile.avatar_url` ada di model, tidak ada di migrasi `profiles` | Query/insert profil gagal atau field diabaikan | Tambahkan migrasi kolom `avatar_url` |
| D-02 | `project_images` hanya menyimpan `image_url` tanpa `image_path` | Objek RustFS tidak dapat dihapus saat gambar diganti/dihapus | Bila unggah ke RustFS dipakai, tambahkan `image_path` (pola `contacts.icon_path`); atau tetapkan URL eksternal saja |
| D-03 | `project_images.is_cover` berupa boolean per baris tanpa batasan | Bisa ada lebih dari satu cover | Tegakkan di validasi/aksi (maksimal satu cover per proyek) |
| D-04 | `project_tools` tanpa timestamp dan soft delete | Konsisten sebagai pivot murni | Tidak perlu diubah |

---

## 10. Rute & Permukaan API

### 10.1 Rute terdaftar saat ini (hasil `route:list`, 26 Desember 2026)

| Metode | URI | Handler | Akses |
|---|---|---|---|
| GET, HEAD | `/` | `welcome::show` | Publik |
| GET, HEAD | `/auth/login` | `auth::login::show` | Hanya tamu (`RedirectIfAuthenticated`) |
| POST | `/auth/login` | `auth::login::store` | Hanya tamu |
| POST | `/contact` | `person::contact::store` | Terautentikasi (`Authenticate`) |
| PUT | `/contact/{contact}` | `person::contact::update` | Terautentikasi |
| DELETE | `/contact/{contact}` | `person::contact::destroy` | Terautentikasi |
| GET, HEAD | `/api/v1/version` | Closure (versi framework) | Publik |
| POST | `/broadcasting/auth` | `laravel::channels::Channels` | Framework |
| GET, POST, HEAD | `/_workflow/resume` | `laravel::url::accept` | Framework |
| GET, HEAD | `/api/v1/{fallback}` | `laravel::table::not_found` | Fallback JSON 404 |
| GET, HEAD | `/{fallback}` | Closure `abort(404)` | Fallback web 404 |

Health check `GET /up` dikonfigurasi melalui `routing.health("/up")` dan tidak tampil pada keluaran `route:list`.

### 10.2 Rute yang diusulkan (belum terdaftar)

| Area | Rute usulan | Handler modul |
|---|---|---|
| Admin | `POST /logout`, `/dashboard`, `/profile`, `/experiences`, `/projects` (beserta tautan/gambar), `/skills/categories`, `/skills/tools`, `/educations`, `/certifications`, `/contacts`, `/inquiries` | `auth`, `person`, `works`, `practice`, `inbox` |
| Publik | `GET /projects/{slug}`; seksi beranda berbasis anchor | `works::project`, `welcome` |

> Catatan konsistensi: rute saat ini memakai `/contact` (tunggal) sedangkan tes memakai `/contacts`; `/api/v1/version` sedangkan `tests/api.rs` memakai `/api/version`. Keduanya perlu diselaraskan.

---

## 11. Validasi, Keamanan, dan Penyimpanan Berkas

### 11.1 Aturan validasi yang sudah diterapkan

**Login** (`Login` di `src/http/handlers/auth/login.rs`)

| Field | Aturan |
|---|---|
| `email` | required, email; ditransformasi ke huruf kecil |
| `password` | required |
| `remember` | opsional, default `false` |

**Kontak — buat** (`ContactInput`)

| Field | Aturan |
|---|---|
| `username` | required, max 255 |
| `platform` | required, max 255 |
| `url` | required, URL valid |
| `icon` | required, gambar, max 2048 KB |
| `is_active` | opsional |
| `display_order` | opsional, min 0 |

**Kontak — ubah** (`UpdateContactInput`): sama seperti buat, kecuali `icon` opsional (gambar, max 2048 KB).

### 11.2 Perilaku aksi kontak

1. **Buat** — `icon` wajib → unggah ke `files/contacts/{platform-slug}-{username-slug}-{rand8}.{ext}` di disk `rustfs` → ambil URL publik → `create!` baris `contacts` (default `is_active=true`, `display_order=0`). Bila penyimpanan DB gagal → hapus berkas yang baru diunggah → kembalikan error.
2. **Ubah** — field opsional memakai nilai lama bila tidak dikirim. Tanpa ikon baru → hanya perbarui field. Dengan ikon baru → unggah baru → perbarui baris → bila gagal hapus berkas baru; bila sukses hapus ikon lama (jika path berbeda).
3. **Hapus** — isi `deleted_at` (soft delete) → hapus objek ikon dari RustFS (error diabaikan).

### 11.3 Keamanan

- Autentikasi sesi (`auth.session::<model::Users<User>>()`); proteksi rute dengan middleware `Authenticate`; halaman login dengan `RedirectIfAuthenticated`.
- Pembatasan login: kunci `login:{email}|{ip}`, 5 percobaan per menit; hit saat gagal, clear saat sukses.
- Kata sandi di-hash framework; `password_hash` dan `remember_token` tidak diserialisasi.
- Unggahan: validasi tipe gambar dan ukuran ≤ 2048 KB; nama berkas disanitasi dengan slug + sufiks acak.
- **Celah yang harus ditutup sebelum produksi**: CORS `api/*` masih `Allowed::Any` untuk origin/metode/header; `APP_DEBUG` pada template `.env.example` bernilai `true`; belum ada logout/rotasi sesi; belum ada prosedur pemulihan akun admin.
- Tidak ada pendaftaran publik; satu akun admin adalah permukaan serangan utama → wajib kata sandi kuat dan prosedur pemulihan (FR-A-08).

---

## 12. Kualitas & Pengujian

| Berkas | Cakupan | Status |
|---|---|---|
| `tests/welcome.rs` | `GET /` merespons 200 | Ada |
| `tests/auth.rs` | Halaman login dirender sebagai Inertia `auth/login`; login valid → redirect `/` dan terautentikasi; kredensial salah → redirect balik, error `login.email`, tetap tamu | Ada |
| `tests/contacts.rs` | Tamu tidak dapat membuat, mengubah, atau menghapus kontak; validasi input buat dan ubah; buat kontak + ikon tersimpan; ubah tanpa ganti ikon; ubah dengan ganti ikon (ikon lama terhapus); hapus → soft delete + ikon terhapus; hapus kontak tak dikenal → 404 | Ada |
| `tests/contacts_rustfs.rs` | Uji integrasi RustFS nyata (di-`#[ignore]`, perlu RustFS berjalan) | Ada (ignored) |
| `tests/api.rs` | `GET /api/version` mengembalikan versi framework | Ada — **path tidak cocok** dengan `/api/v1/version` |

**Kesenjangan pengujian:** belum ada tes untuk modul selain auth dan kontak; belum ada tes UI frontend (selain rangkaian `svelte-check` / `vp check`); dua berkas tes memakai path yang tidak sesuai rute terdaftar (`/contacts` vs `/contact`, `/api/version` vs `/api/v1/version`).

**Perintah verifikasi** (dari `AGENTS.md` dan `package.json`): `cargo test`, `cargo clippy --all-targets`, `cargo fmt`, `bun run check`, `bun run types:check`, `bun run build`.

---

## 13. Rencana Rilis & Prioritas

| Fase | Isi | Modul / FR | Kriteria keluar |
|---|---|---|---|
| Fase 0 — Fondasi (saat ini) | Skema lengkap, autentikasi, CRUD kontak + media, tes | FR-A-01..06, FR-G-01..03, FR-G-06, FR-K | Tes auth dan kontak lulus; rute terverifikasi |
| Fase 1 — MVP konten & publik | CRUD semua entitas konten + UI admin + beranda publik + detail proyek + formulir dan inbox inquiry | FR-B, FR-C, FR-D-01..07, FR-E, FR-F, FR-G-04, FR-G-05, FR-G-07, FR-H-01, FR-H-03, FR-H-04, FR-I-01..03, FR-I-05, FR-J-01..03, FR-A-07 | Semua seksi beranda terisi dari DB; admin dapat mengelola seluruh konten; inquiry tercatat dan statusnya dapat diubah |
| Fase 2 — Penyempurnaan | SEO, notifikasi inquiry, keamanan produksi, ubah sandi, pengurutan lanjutan | FR-H-02, FR-H-05, FR-H-06, FR-I-04, FR-J-04, FR-A-08, NFR-02 | Checklist keamanan produksi terpenuhi; SEO dasar aktif |
| Fase 3 — Opsional | Unggah gambar proyek ke RustFS, dasbor ringkas, unggah avatar, analitik | FR-D-08, FR-D-09, FR-J-05, FR-B-03 | Disetujui pemilik berdasarkan kebutuhan |

**Kriteria keluar MVP (ringkas):**

1. Semua konten publik berasal dari basis data dan dapat dikelola lewat UI admin.
2. Hanya administrator terautentikasi yang dapat mengakses rute manajemen.
3. Inquiry dapat dikirim pengunjung dan ditindaklanjuti admin sampai berstatus `archived`.
4. Tidak ada berkas yatim saat unggah, ganti, atau hapus ikon.
5. Seluruh tes lulus dan `bun run build` sukses.

---

## 14. Asumsi, Dependensi, dan Pertanyaan Terbuka

### Asumsi

- **A-01** — Satu pemilik/administrator; tidak ada multi-pengguna.
- **A-02** — Pengunjung bersifat anonim dan hanya membaca konten publik.
- **A-03** — Konten disediakan pemilik; keakuratan kredensial menjadi tanggung jawab pemilik.
- **A-04** — RustFS tersedia dan URL publiknya dapat diakses.
- **A-05** — Bahasa konten utama: Indonesia (dapat diubah; lihat Q-01).
- **A-06** — Inquiry ditindaklanjuti di luar aplikasi (misalnya email) pada rilis awal.
- **A-07** — Beranda publik berupa satu halaman dengan seksi ber-anchor + halaman detail proyek (lihat Q-02).

### Dependensi

- Laravel for Rust 0.4 (`Cargo.toml`), Inertia v3 (`@inertiajs/svelte`), Svelte 5, Tailwind CSS v4, Vite Plus, Node ≥ 22.18.
- Layanan: basis data via `DATABASE_URL`, RustFS, opsional Redis, antrian, Sentry.
- Frontend aktual memakai Svelte 5, berbeda dari `AGENTS.md` yang menyebut React — dokumen ini mengacu pada kode aktual; `AGENTS.md` perlu diperbarui.

### Pertanyaan terbuka

| ID | Pertanyaan | Dampak bila belum dijawab |
|---|---|---|
| Q-01 | Bahasa konten: Indonesia saja, Inggris, atau dua bahasa? | Struktur field, SEO, dan i18n |
| Q-02 | Beranda satu halaman ber-anchor atau halaman terpisah per seksi? | Desain rute dan navigasi |
| Q-03 | Gambar proyek: URL eksternal atau unggah ke RustFS? Bagaimana aturan cover? | Skema `project_images`, kebutuhan kolom path |
| Q-04 | Avatar profil: URL saja atau unggah berkas? | Kolom `avatar_url`, penyimpanan, batas ukuran |
| Q-05 | Kanal notifikasi inquiry baru: email (penyedia mana), dalam aplikasi, atau tidak sama sekali? | Antrian, konfigurasi mail, FR-H-05 |
| Q-06 | Kebijakan retensi dan penghapusan data inquiry? | Kepatuhan privasi, FR-H-06 |
| Q-07 | Apakah `/contact` dipertahankan atau diselaraskan menjadi `/contacts`? | Konsistensi rute dan tes |
| Q-08 | Perlukah multi-admin atau peran tambahan? | Skema (tidak ada `user_id` selain `profiles`) |
| Q-09 | Apa target KPI resmi dan bagaimana mengukur kunjungan tanpa modul analitik? | NFR-01, BRD §10 |
| Q-10 | Apakah `project_images.is_cover` dibatasi maksimal satu per proyek? | Validasi dan tampilan |

---

## 15. Glosarium

| Istilah | Arti |
|---|---|
| Inertia | Lapisan yang menghubungkan handler Rust dengan halaman Svelte; halaman menerima props dari server |
| Laravel for Rust | Framework web backend (versi 0.4) yang dipakai aplikasi ini |
| RustFS | Penyimpanan objek kompatibel-S3 tempat ikon/gambar disimpan (disk `rustfs`) |
| Model | Struktur data domain yang dipetakan ke tabel basis data (`#[model]`) |
| Migrasi | Berkas yang mendefinisikan perubahan skema basis data |
| Soft delete | Penghapusan dengan mengisi `deleted_at`; data tetap tersimpan |
| Slug / route key | Identitas proyek berbasis teks URL (`projects.slug`) |
| Inquiry | Pesan masuk dari pengunjung |
| Tool | Teknologi/perkakas dalam katalog keterampilan (misalnya framework, aplikasi) |
| MoSCoW | Skema prioritas Must / Should / Could / Won't |
| FR / BR / NFR | Functional Requirement / Business Requirement / Non-Functional Requirement |
