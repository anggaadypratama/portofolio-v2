# Laporan Pengembangan, Pengujian, dan E2E — Portofolio V2

Tanggal: 27 Desember 2026
Lingkungan: lokal macOS, aplikasi `http://localhost:8080`, RustFS Docker `http://localhost:9000` (`portofolio`/bucket `portofolio`), basis data SQLite lokal.
Acuan: `docs/BRD.md`, `docs/PRD.md`.

## 1. Ringkasan

Aplikasi Portofolio V2 sudah diimplementasikan mengikuti struktur yang ada: backend Laravel for Rust (models, migrations, handlers, actions, domain), frontend Inertia v3 + Svelte 5 + TypeScript + Tailwind v4 dengan pemisahan **Atomic Design** (atoms → molecules → organisms → templates → pages), serta dashboard admin berbasis komponen **Flowbite Svelte**.

Hasil verifikasi akhir:

| Pemeriksaan | Hasil |
|---|---|
| `cargo test` | **53 lulus, 0 gagal, 1 ignored** (uji integrasi RustFS nyata) |
| `cargo test --test contacts_rustfs -- --ignored` | **lulus** dengan RustFS nyata berjalan |
| `cargo clippy --all-targets` | **0 warning, 0 error** |
| `cargo fmt` | bersih |
| `npm run check` | **0 warning, 0 error** pada 71 file |
| `npm run types:check` | **svelte-check: 0 error, 0 warning** |
| `npm run build` | **sukses** (Vite Plus) |
| E2E browser (desktop, mobile, dark, admin + RustFS) | **semua skenario utama lulus**; lihat §5 |

MVP yang diwajibkan PRD sudah berjalan ujung-ke-ujung: seluruh konten publik berasal dari basis data dan dikelola dari UI admin, rute manajemen terlindungi autentikasi, inquiry tercatat dan statusnya dapat ditindaklanjuti, serta unggah/ganti/hapus ikon kontak ke RustFS tidak menyisakan berkas yatim.

## 2. Ruang Lingkup yang Diimplementasikan

### Backend (Rust / Laravel for Rust 0.4)
- Autentikasi: login sesi, remember, rate limit login yang sudah ada, **logout** (`POST /logout`), intended redirect, `RedirectIfAuthenticated`, `Authenticate` pada seluruh rute admin.
- Profil: `GET/PUT /profile` (satu profil per pengguna), migrasi `avatar_url` (menutup D-01).
- Pengalaman: CRUD `/experiences`, soft delete, melepas relasi proyek (`experience_id` → null) tanpa menghapus proyek.
- Proyek: CRUD `/projects` (route key `slug`), sinkronisasi tools `project_tools`, sub-resource tautan & gambar, aturan **maksimal satu cover** per proyek (cover baru membersihkan cover lain), halaman publik `/projects/{slug}` (404 untuk slug tak dikenal/terhapus).
- Keterampilan: CRUD kategori (`/skills/categories`) dan tools (`/skills/tools`), unik nama, `display_order ≥ 0`, cascade soft delete kategori → tools + pelepasan pivot proyek.
- Pendidikan & sertifikasi: CRUD, validasi tanggal, tautan kredensial/badge opsional tervalidasi URL.
- Kontak: CRUD `/contacts`, daftar/form admin, unggah ikon ke RustFS dengan kompensasi hapus bila DB gagal, penggantian menghapus ikon lama, hapus lunak menghapus objek RustFS, validasi gambar ≤ 2 MB, status aktif, urutan tampil.
- Inquiry: `POST /inquiries` publik (rate limit 3/10 menit), kotak masuk admin dengan filter status, detail, perubahan status `unread → read → replied → archived`, hapus lunak, validasi status.
- Beranda publik `GET /`: seluruh seksi (`profil`, `pengalaman`, `proyek`, `keterampilan`, `pendidikan`, `sertifikasi`, `kontak` + formulir pesan) dari basis data; hanya kontak aktif & belum terhapus; proyek unggulan lebih dulu; relasi tools/links/images ter-eager-load.
- SEO server-side (`laravel::head`): title dinamis, meta description, canonical, Open Graph (image cover/avatar bila ada), Twitter card default; halaman admin `noindex, nofollow` + title per halaman; login `Masuk`.
- Platform: `/up`, `/api/v1/version`, disk `rustfs`, health check; CORS API masih konfigurasi bawaan (lihat §8).

### Frontend (Svelte 5 + Inertia v3 + Tailwind v4)
- Atomic design: `components/atoms`, `molecules`, `organisms`, `templates`, dan `pages`; `lib/format.ts` untuk format tanggal/slug/perhitungan pengalaman; `types/` untuk tipe bersama.
- Situs publik: navbar responsif + drawer mobile, hero, pengalaman, proyek, keterampilan, pendidikan, sertifikasi, kontak + formulir inquiry, footer, halaman detail proyek, mode gelap responsif.
- Dashboard admin Flowbite: sidebar + layout admin, kartu KPI, ringkasan status inquiry, pintasan modul, tabel pesan terbaru; halaman CRUD untuk semua modul konten + inbox; toast sukses; konfirmasi hapus (`ConfirmDeleteButton`); pratinjau unggah ikon kontak; form menampilkan error validasi per field (`aria-invalid`).
- Perbaikan UX yang ditemukan saat review visual: menghapus pil lokasi duplikat pada kartu hero, menyelaraskan salinan pengalaman (4+ → 6+ tahun), label statistik (`Pengalaman`, `Proyek`, `Jabatan`), menghapus tombol dekoratif ambigu di kartu avatar, form inquiry `resetOnSuccess` + `preserveScroll`, memperbaiki slug gambar seeder yang 404 (`lms.svg` → `nusantara-learning.svg`).

## 3. Struktur Kode Baru/Diubah (Utama)

- Backend: `src/http/handlers/{auth,dashboard,inbox,person,practice,works}/…`, `src/actions/…`, `src/domain/…`, `src/models/…`, `src/config/filesystems.rs`, migrasi `add_avatar_url_to_profiles_table` dan `add_icon_path_to_contacts_table`, `src/routes/web.rs`, `src/app.rs` (global head defaults), `database/seeders/mod.rs` (data demo lengkap).
- Frontend: `resources/js/components/{atoms,molecules,organisms,templates}/…`, `resources/js/pages/{Welcome,Error,projects/Show,auth/login,admin/...}/…`, `resources/js/lib/format.ts`, `resources/js/types/index.ts`, `resources/css/app.css`.
- Pengujian: `tests/{api,auth,welcome,contacts,contacts_rustfs,profile,experiences,projects,skills,educations,certifications,inquiries,dashboard}.rs`, helper `tests/common/mod.rs`.
- Aset demo: `public/demo/` (avatar, ikon kontak, tools, gambar proyek, sertifikat) — semua URL demo terverifikasi 200.

## 4. Pengujian Backend & Kualitas

Total **53 tes fitur lulus**, tersebar: api (2), auth (6), welcome (2), contacts (11), dashboard (2), educations (4), experiences (4), inquiries (5), profile (3), projects (6), skills (4), certifications (4); ditambah 1 tes integrasi RustFS nyata (`tests/contacts_rustfs.rs`) yang lulus saat dijalankan `--ignored` terhadap container RustFS.

Cakupan utama tes: render halaman Inertia & props, proteksi tamu untuk semua modul admin, validasi input & error bag, keunikan slug/nama, soft delete & kaskade relasi, aturan cover tunggal, urutan/filter publik, rate limit inquiry, siklus status inquiry, ringkasan dashboard, dan integritas unggah/hapus objek RustFS.

Lint/type/build frontend: `npm run check` dan `npm run types:check` bersih pada 71 file; `npm run build` sukses.

## 5. E2E Browser (Bukti Nyata)

Semua bukti screenshot tersimpan di `docs/e2e/screenshots/`; data terstruktur di `docs/e2e/results.json`.

| Skenario | Hasil |
|---|---|
| Beranda publik (1440×1000, terang) | Judul & H1 benar; 7 seksi ditemukan; **overflow horizontal 0px**; setelah scroll penuh semua gambar lazy termuat, **0 gambar rusak** |
| Detail proyek via klik kartu | `/projects/nusantara-learning-platform`; judul/h1 benar; 2 tautan eksternal; cover & galeri tampil; 0 gambar rusak; overflow 0 |
| Kirim inquiry dari beranda | Toast “Pesan Anda berhasil terkirim. Terima kasih!”; tersimpan `unread`; setelah perbaikan **field ter-reset** dan **posisi scroll dipertahankan** |
| Proteksi rute admin | Tamu `/dashboard` → `/auth/login`; setelah logout `/dashboard` → `/auth/login`; meta admin `noindex, nofollow`; title dashboard `Dashboard · Portofolio` |
| Dashboard admin (login akun seeder) | Kartu KPI, ringkasan status inquiry, pintasan konten, tabel pesan terbaru tampil benar |
| CRUD pengalaman | Tambah “PT E2E Nusantara / QA Engineer” → toast sukses, baris muncul (5 → 6); hapus → toast “Pengalaman dihapus.”, baris hilang (6 → 5), soft delete |
| Unggah ikon kontak ke RustFS | Pratinjau file tampil; submit sukses → baris “E2E Channel” muncul dengan ikon; objek `files/contacts/e2e-channel-e2e-user-rKkJGstf.png`; URL publik 200 `image/png`; hapus → baris hilang, objek URL **404** dan soft delete |
| Tindak lanjut inquiry | Filter `?status=unread` (1 baris); buka detail; ubah `unread → replied`; toast “Status pesan diperbarui.”; badge status berubah |
| Logout | Tombol keluar di sidebar → redirect `/`; area admin tidak dapat diakses lagi |
| Mobile 390×844 | Beranda & detail proyek **overflow 0px**, menu drawer terbuka, 0 gambar rusak |
| Mode gelap | Beranda desktop dengan `prefers-color-scheme: dark` dirender konsisten |

Temuan yang diperbaiki selama E2E:
1. Halaman error 500 saat start karena `APP_KEY` kosong → dijalankan `key:generate` (dan `.env` lokal terisi).
2. Gambar cover proyek 404 (`demo/projects/lms.svg`) → slug seeder diselaraskan ke `nusantara-learning.svg`; terverifikasi 200.
3. URL publik ikon RustFS awalnya **403** (bucket belum public-read) → kebijakan bucket `PublicReadGetObject` dipasang pada RustFS lokal; terverifikasi 200 untuk ikon, lalu 404 setelah dihapus. **Catatan operasional:** lingkungan produksi wajib menetapkan kebijakan serupa atau reverse proxy/URL publik yang dapat dibaca.
4. Form inquiry tidak reset setelah sukses dan halaman kembali ke posisi awal → ditambahkan `resetOnSuccess` dan `preserveScroll`; diverifikasi ulang (nilai kosong, `scrollY` tetap 5665).
5. `svelte:head` di halaman tidak mengalahkan head default Inertia → metadata dipindah ke server (`head::merge`, `with_head`) sehingga title/description/OG/canonical/robots terkirim di HTML awal dan terbaca crawler.
6. Review visual hero menemukan pil lokasi duplikat, salinan 4+ vs 6+ tahun, label statistik ambigu, dan tombol sparkle dekoratif → diperbaiki.

## 6. Performa (Pengukuran Nyata)

Diukur lokal (loopback, binary debug, SQLite):

- HTTP 60 request per endpoint: `/` p50 **5.4 ms**, p95 **5.7 ms**; detail proyek p50 2.1 ms, p95 **3.1 ms**; `/api/v1/version` p95 0.6 ms; `/up` p95 0.4 ms; aset statis avatar p95 0.5 ms.
- Muat pertama beranda di browser (cache kosong): TTFB 11 ms, DOMContentLoaded **104 ms**, load **105 ms**, 59 resource, transfer ~778 KB (termasuk 52 gambar demo & font), 680 node DOM.
- Build aset (tidak terkompresi): total JS 570 KB, CSS 274 KB, 45 file; laporan Vite: app JS 192.37 KB (gzip 64.63 KB), Welcome 28.54 KB (gzip 7.91 KB), format chunk 223.51 KB (gzip 50.05 KB).
- Tidak ada overflow horizontal pada desktop 1440 px maupun mobile 390 px; setelah scroll penuh tidak ada gambar rusak.
- Catatan: angka di atas adalah baseline lokal, bukan benchmark produksi; target NFR-01 (p95 < 500 ms) terpenuhi dengan margin besar pada pengukuran ini, tetapi perlu diukur ulang pada build release + Postgres + hosting sebenarnya. FCP pada headless harness tidak konsisten sehingga tidak dilaporkan.

## 7. Checklist Kriteria Keluar MVP (PRD §13)

- [x] Semua konten publik berasal dari basis data dan dapat dikelola lewat UI admin.
- [x] Hanya administrator terautentikasi yang dapat mengakses rute manajemen.
- [x] Inquiry dapat dikirim pengunjung dan ditindaklanjuti admin sampai berstatus `archived` (status lain + hapus juga tersedia).
- [x] Tidak ada berkas yatim saat unggah, ganti, atau hapus ikon (teruji unit + integrasi RustFS + E2E).
- [x] Seluruh tes lulus dan `npm run build` sukses.
- [x] SEO dasar, responsif, dan mode gelap aktif.

## 8. Keterbatasan & Tindak Lanjut (Jujur)

- **Produksi:** CORS API masih `Any` dari kerangka awal; `APP_DEBUG` pada `.env.example` masih `true`; belum ada rotasi/pemulihan kata sandi admin (FR-A-08, Should). Sebelum rilis: batasi origin, `APP_DEBUG=false`, ganti kata sandi akun seeder, dan pastikan bucket RustFS punya kebijakan public-read hanya untuk prefix media yang perlu.
- **Fitur Should/Could belum dikerjakan:** notifikasi email inquiry (FR-H-05), kebijakan retensi/penghapusan data inquiry (FR-H-06), unggah avatar profil ke RustFS (FR-B-03, avatar saat ini URL), unggah gambar proyek ke RustFS (FR-D-09, gambar berbasis URL + aturan cover), honeypot spam (rate limit sudah ada), SSR opsional.
- **Aksesibilitas:** label, `aria-invalid`, dan navigasi keyboard dasar tersedia, tetapi belum diaudit dengan axe/Lighthouse formal.
- **UI nice-to-have:** kartu “Status pesan masuk” di dashboard menyisakan ruang kosong; grid “Konten situs” 7 item menyisakan satu kartu yatim; drawer mobile publik belum memakai scrim penuh; pil sosial hero mobile dapat wrap tidak rata; halaman detail proyek dapat ditambah breadcrumb/back link. Semua non-blokir.
- **E2E:** skenario browser dijalankan dengan browser harness (Chromium) dan direkam sebagai bukti screenshot/JSON; belum ada suite Playwright yang di-commit ke repo. Backend fitur sudah tercakup tes Rust.
- **Data:** basis data lokal di-reseed bersih setelah E2E; akun admin seeder tetap memakai kredensial pengembangan — wajib diganti di produksi.
