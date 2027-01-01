# Panduan Struktur Folder & File Laravel (`aplikasi-pos`)

Dokumen ini berisi penjelasan rinci mengenai fungsi dari masing-masing folder dan file konfigurasi di dalam proyek Laravel (`aplikasi-pos`) agar kamu tidak hilang arah saat mengembangkan aplikasi.

---

## 1. Folder Utama (Root Directory)

| Folder | Fungsi |
| :--- | :--- |
| **`app/`** | Inti dari aplikasi Laravel. Berisi logika bisnis, model database, controller, form request, middleware, dan lainnya. |
| **`bootstrap/`** | Berisi file untuk memulai (booting) framework Laravel (`app.php`) dan folder `cache/` untuk menyimpan file cache optimasi framework. |
| **`config/`** | Berisi semua file konfigurasi aplikasi (database, mail, session, auth, filesystem/storage, app, dll). |
| **`database/`** | Berisi hal-hal terkait struktur dan data awal database (migrations, seeders, factories). |
| **`public/`** | Titik masuk (entry point) aplikasi web (`index.php`). Juga tempat menyimpan aset publik yang bisa diakses langsung oleh browser (gambar, favicon, hasil build Vite di `public/build/`, dan symlink `public/storage/`). |
| **`resources/`** | Berisi aset mentah yang belum di-compile seperti CSS, JavaScript/TypeScript (React + Inertia), dan template Blade (`views/`). |
| **`routes/`** | Tempat mendefinisikan semua rute/URL aplikasi (`web.php` untuk halaman web utama, `settings.php` untuk rute pengaturan). |
| **`storage/`** | Tempat menyimpan file yang dihasilkan oleh aplikasi: `storage/logs/` (log error), `storage/app/public/` (file upload user seperti gambar produk), serta cache & session. |
| **`tests/`** | Berisi kode pengujian otomatis (Unit test dan Feature test) menggunakan PHPUnit/Pest. |
| **`vendor/`** | Tempat library/package PHP dari Composer disimpan. **Jangan pernah mengedit isi folder ini secara manual.** |
| **`node_modules/`** | Tempat library/package JavaScript dari NPM/PNPM disimpan. **Jangan pernah mengedit isi folder ini secara manual.** |
| **`.github/`** | Berisi konfigurasi GitHub, seperti GitHub Actions (CI/CD workflows) untuk otomatisasi testing atau deployment. |
| **`.agents/`** | Folder konfigurasi/instruksi khusus untuk AI coding agent. |

---

## 2. Subfolder Penting (Lebih Rinci)

### Di dalam `app/`
- **`app/Http/Controllers/`**: Pengatur alur *request-response*. Menerima input dari user, memprosesnya lewat Model, lalu mengembalikan tampilan (Inertia) atau redirect.
- **`app/Http/Requests/`**: Berisi **Form Request** (seperti `StoreProdukRequest.php`, `UpdateProdukRequest.php`) untuk memvalidasi input sebelum masuk ke Controller. Jika validasi gagal, Laravel otomatis mengembalikan error ke frontend.
- **`app/Http/Middleware/`**: Filter yang dijalankan sebelum request masuk ke Controller (misalnya cek login `auth`, cek verifikasi email, atau sharing data global Inertia).
- **`app/Models/`**: Berisi class Model Eloquent yang merepresentasikan tabel di database (misalnya `produk.php`, `kategori.php`), lengkap dengan `$fillable` dan relasi (`hasMany`, `belongsTo`).
- **`app/Actions/`**: Berisi class-class kecil yang masing-masing menangani satu aksi spesifik (misalnya aksi autentikasi/Fortify).
- **`app/Concerns/`**: Berisi *Traits* PHP yang digunakan ulang di beberapa class (misalnya validasi atau helper bersama).
- **`app/Console/`**: Berisi custom command Artisan yang dibuat sendiri.
- **`app/Providers/`**: Berisi Service Providers untuk mendaftarkan layanan atau konfigurasi saat aplikasi berjalan (misalnya `AppServiceProvider.php`).

### Di dalam `database/`
- **`database/migrations/`**: Berisi file migrasi untuk membuat, mengubah, atau menghapus tabel database secara terstruktur (*version control* untuk skema database).
- **`database/seeders/`**: Berisi script untuk mengisi data awal/dummy ke dalam database (misalnya membuat akun admin default).
- **`database/factories/`**: Berisi cetak biru (*blueprint*) untuk menghasilkan data palsu secara massal saat testing atau seeding.

### Di dalam `resources/`
- **`resources/js/`**: Berisi kode frontend JavaScript/TypeScript & React (halaman Inertia di `pages/`, komponen UI di `components/`, hooks, dan entry point `app.tsx`).
- **`resources/css/`**: Berisi file styling CSS/Tailwind mentah sebelum di-compile oleh Vite.
- **`resources/views/`**: Berisi template HTML Blade (misalnya `app.blade.php` sebagai root template untuk Inertia/React).

### Di dalam `storage/`
- **`storage/app/public/`**: Tempat file upload (seperti gambar produk di folder `produk/`) disimpan secara fisik. Agar bisa diakses browser, jalankan `php artisan storage:link` untuk membuat pintasan ke `public/storage/`.
- **`storage/logs/`**: Berisi file `laravel.log` untuk melacak pesan error saat aplikasi berjalan.

---

## 3. File Konfigurasi & Pendukung di Root

### File Inti Laravel & Environment
- **`artisan`**: File CLI (Command Line Interface) bawaan Laravel. Digunakan untuk menjalankan perintah seperti `php artisan migrate`, `php artisan serve`, `php artisan make:controller`, `php artisan storage:link`, dll.
- **`.env`**: Menyimpan konfigurasi sensitif dan spesifik lingkungan (*environment*), seperti koneksi database, `APP_KEY`, API key, dan mode debug. **File ini tidak boleh di-commit ke Git.**
- **`.env.example`**: Contoh/template dari file `.env` yang aman untuk di-commit ke Git sebagai panduan bagi developer lain.

### Manajemen Package (Dependency)
- **`composer.json`**: Daftar library PHP yang dibutuhkan proyek beserta script Composer.
- **`composer.lock`**: Mengunci versi pasti dari setiap library PHP yang terinstal agar sama di semua komputer/server.
- **`package.json`**: Daftar library JavaScript/TypeScript (React, Vite, Tailwind, dll) dan script perintah seperti `npm run dev` atau `npm run build`.
- **`package-lock.json`**: Mengunci versi pasti dari setiap library JS yang terinstal melalui NPM.
- **`pnpm-workspace.yaml` & `.npmrc`**: Konfigurasi untuk package manager PNPM/NPM.

### Kualitas Kode, Testing & Static Analysis
- **`phpstan.neon`**: File konfigurasi untuk **PHPStan** (alat *Static Analysis* PHP). Fungsinya memeriksa kode PHP untuk menemukan potensi bug, kesalahan tipe data, atau method yang tidak ada **tanpa harus menjalankan aplikasinya**.
- **`pint.json`**: File konfigurasi untuk **Laravel Pint**. Fungsinya merapikan gaya penulisan kode (*code formatter/linter*) PHP agar sesuai standar Laravel.
- **`phpunit.xml`**: File konfigurasi untuk **PHPUnit**, digunakan untuk mengatur cara menjalankan *automated testing* di folder `tests/`.

### Frontend, Build & TypeScript
- **`vite.config.ts`**: Konfigurasi **Vite**, yaitu *build tool* modern yang meng-compile file React/TSX dan CSS menjadi aset siap pakai di browser dengan fitur *Hot Module Replacement* (live reload cepat).
- **`tsconfig.json`**: Konfigurasi **TypeScript** (mengatur aturan pengecekan tipe data, path alias seperti `@/*`, dan target kompilasi).
- **`components.json`**: File konfigurasi untuk **shadcn/ui** (mengatur lokasi komponen UI, styling Tailwind, dan alias import).

### Konfigurasi Git, Editor & AI Tools
- **`.gitignore`**: Daftar file dan folder (seperti `.env`, `vendor/`, `node_modules/`) yang **diabaikan** agar tidak ikut ter-upload ke Git.
- **`.gitattributes`**: Mengatur cara Git menangani format file tertentu (misalnya *line endings* LF vs CRLF).
- **`.editorconfig`**: Menyeragamkan pengaturan dasar editor (ukuran indentasi, spasi vs tab, charset) antar developer.
- **`AGENTS.md`, `boost.json`, `opencode.json`**: File konfigurasi/panduan konteks untuk asisten AI / tooling pengembangan.
