# Materi Pembelajaran — Sistem POS (`aplikasi-pos`)

Folder ini berisi dokumentasi dan catatan pembelajaran untuk proyek **Sistem POS** menggunakan Laravel, Inertia.js, React, dan TypeScript.

## Daftar Materi

- **[setup.md](setup.md)** — Panduan setup awal proyek dan konfigurasi lingkungan pengembangan.
- **[bagianFolder.md](bagianFolder.md)** — Penjelasan struktur folder Laravel (`app/`, `database/`, `resources/`, dll.) beserta fungsi file konfigurasi seperti `phpstan.neon`, `pint.json`, `phpunit.xml`, dan `vite.config.ts`.
- **[update.md](update.md)** — Catatan pembaruan dan progres pengembangan proyek.

---

## Catatan Progres Belajar (Backend CRUD & Database)

Berikut rangkuman hal-hal yang sudah dikerjakan untuk memahami alur logika CRUD backend dan database di Laravel:

1. **Membuat Struktur Tabel Database (Migrations)**
   - Membuat migration untuk tabel `kategori` dan `produk` di folder `database/migrations/`.
2. **Membuat Model & Relasi (Eloquent)**
   - Mengatur atribut `$fillable` / `#[Fillable]` dan relasi antar tabel pada model `kategori` (`hasMany`) dan `produk` (`belongsTo`).
3. **Validasi Input (Form Request)**
   - Membuat `StoreProdukRequest` dan `UpdateProdukRequest` di `app/Http/Requests/` untuk memisahkan aturan validasi dari controller.
4. **Logika CRUD di Controller**
   - **`produkController.php`**: Mengimplementasikan `index()` (ambil data + relasi kategori, kirim ke Inertia), `store()` (simpan data + upload gambar ke `public` storage), `update()` (update data + hapus gambar lama jika ada gambar baru), dan `destroy()` (hapus gambar dari storage + hapus data).
   - **`kategoriController.php`**: Mengimplementasikan `index()`, `store()`, `update()`, dan `destroy()` untuk manajemen kategori.
5. **Mendaftarkan Route (`routes/web.php`)**
   - Menggunakan `Route::resource('produk', ...)` dan `Route::resource('kategori', ...)` dengan `->except(['create', 'show', 'edit'])` karena tampilan form ditangani langsung oleh modal/halaman Inertia di `index`.
