# Materi Pembelajaran — Sistem POS (`aplikasi-pos`)

Folder ini berisi dokumentasi dan catatan pembelajaran untuk proyek **Sistem POS** menggunakan Laravel, Inertia.js, React, dan TypeScript.

## Daftar Materi

- **[setup.md](setup.md)** — Panduan setup awal proyek dan konfigurasi lingkungan pengembangan.
- **[bagianFolder.md](bagianFolder.md)** — Penjelasan rinci struktur folder Laravel (`app/`, `database/`, `resources/`, `storage/`, dll.) beserta fungsi file konfigurasi seperti `phpstan.neon`, `pint.json`, `phpunit.xml`, dan `vite.config.ts`.
- **[update.md](update.md)** — Catatan pembaruan dan progres pengembangan proyek.

---

## Catatan Progres Belajar (Backend CRUD & Database)

Berikut rangkuman hal-hal yang sudah dikerjakan beserta penjelasan singkat logikanya:

1. **Membuat Struktur Tabel Database (Migrations)**
   - Membuat migration untuk tabel `kategori` dan `produk` di `database/migrations/`.
   - **Logika**: Migration berfungsi sebagai *version control* struktur database agar kolom dan relasi (seperti `kategori_id` pada `produk`) konsisten di setiap komputer.
2. **Membuat Model & Relasi (Eloquent)**
   - Mengatur `$fillable` / `#[Fillable]` dan relasi pada model `kategori` (`hasMany`) dan `produk` (`belongsTo`).
   - **Logika**: `$fillable` melindungi database dari *mass assignment* (hanya kolom tertentu yang boleh diisi langsung), sedangkan relasi memudahkan pengambilan data terkait (misal: mengambil nama kategori dari sebuah produk).
3. **Validasi Input (Form Request)**
   - Membuat `StoreProdukRequest` dan `UpdateProdukRequest` di `app/Http/Requests/`.
   - **Logika**: Validasi dijalankan otomatis **sebelum** masuk ke method Controller. Jika input tidak valid, Laravel langsung mengembalikan pesan error ke frontend tanpa mengeksekusi kode simpan/update.
4. **Logika CRUD di Controller**
   - **`produkController.php`**:
     - `index()`: Mengambil data produk beserta relasi kategorinya (`Produk::with('kategori')`) agar tidak terjadi *N+1 query*, lalu mengirimkannya ke halaman Inertia `produk/index`.
     - `store()`: Mengambil data tervalidasi (`$request->validated()`), menyimpan file gambar ke disk `public` jika ada, lalu menyimpan record baru ke database dan redirect ke `produk.index`.
     - `update()`: Jika ada gambar baru yang diupload, gambar lama dihapus dulu dari `Storage` (`Storage::disk('public')->delete(...)`) agar tidak menumpuk sampah file, lalu data diperbarui.
     - `destroy()`: Menghapus file gambar dari `Storage` (jika ada) sebelum menghapus record produk dari database.
   - **`kategoriController.php`**:
     - Mengimplementasikan `index()`, `store()`, `update()`, dan `destroy()` dengan pola validasi langsung di controller (`$request->validate(...)`).
5. **Mendaftarkan Route (`routes/web.php`)**
   - Menggunakan `Route::resource('produk', ...)` dan `Route::resource('kategori', ...)` dengan `->except(['create', 'show', 'edit'])`.
   - **Logika**: Satu baris `Route::resource` otomatis membuat route `GET` (index), `POST` (store), `PUT/PATCH` (update), dan `DELETE` (destroy). Route `create`, `show`, dan `edit` dikecualikan karena tampilan form ditangani langsung oleh modal/komponen React di halaman `index`.
