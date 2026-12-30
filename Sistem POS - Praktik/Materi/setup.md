## REACT 19

### Penjelasan
React 19 adalah versi terbaru dari library JavaScript untuk membangun antarmuka pengguna (UI) berbasis komponen (*component-based*). Di React 19, pengelolaan *state* asinkron, form, dan pembaruan UI menjadi lebih efisien berkat fitur seperti *Actions* (`useActionState`), *optimistic updates* (`useOptimistic`), serta peningkatan performa rendering dan dukungan *ref* sebagai prop langsung tanpa `forwardRef`.

### Instalasi
Di proyek Laravel 13 dengan Vite, React 19 dan plugin Vite-nya diinstal menggunakan `npm`:
```bash
npm install react@^19 react-dom@^19
npm install -D @vitejs/plugin-react
```
Lalu aktifkan plugin React di `vite.config.js`:
```js
import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import react from '@vitejs/plugin-react';

export default defineConfig({
    plugins: [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.jsx'],
            refresh: true,
        }),
        react(),
    ],
});
```

### Penggunaan pada POS Ini
- **Halaman Kasir (POS)**: Mengelola *state* keranjang belanja (*cart*), perhitungan subtotal/diskon/pajak secara *real-time*, serta interaksi tombol produk dan pembayaran tanpa *reload* halaman.
- **Komponen Reusable**: Membuat komponen seperti kartu produk, modal pembayaran, tabel transaksi, dan formulir input barang/pelanggan agar mudah dipelihara.
- **Dashboard & Laporan**: Menampilkan grafik penjualan, ringkasan stok, dan filter data secara interaktif.

---

## INERTIA

### Penjelasan
Inertia.js adalah *adapter* yang menghubungkan backend (seperti Laravel) dengan frontend (seperti React) tanpa perlu membuat API REST/GraphQL secara terpisah. Inertia memungkinkan kita membangun *Single Page Application* (SPA) modern sambil tetap menggunakan *routing*, *controller*, dan *middleware* bawaan Laravel.

### Instalasi
1. **Sisi Server (Laravel 13)**:
```bash
composer require inertiajs/inertia-laravel
php artisan inertia:middleware
```
Daftarkan `HandleInertiaRequests` di `bootstrap/app.php` pada bagian `withMiddleware`:
```php
->withMiddleware(function (Middleware $middleware) {
    $middleware->web(append: [
        \App\Http\Middleware\HandleInertiaRequests::class,
    ]);
})
```
Lalu buat root template `resources/views/app.blade.php` dengan directive `@viteReactRefresh`, `@vite(['resources/css/app.css', 'resources/js/app.jsx'])`, dan `@inertiaHead` / `@inertia`.

2. **Sisi Client (React)**:
```bash
npm install @inertiajs/react
```
Konfigurasikan `createInertiaApp` di `resources/js/app.jsx` untuk merender halaman React dari folder `resources/js/Pages`.

### Penggunaan pada POS Ini
- **Navigasi SPA Cepat**: Perpindahan antar halaman (misalnya dari halaman Kasir ke Manajemen Produk, Riwayat Transaksi, atau Laporan) terasa instan tanpa *full page reload*.
- **Pengiriman Data Langsung dari Controller**: Data produk, kategori, pelanggan, dan riwayat transaksi dikirim langsung dari Laravel Controller ke komponen React melalui `Inertia::render(...)`.
- **Validasi & Form Handling**: Menggunakan `useForm` dari Inertia untuk mengirim transaksi penjualan, menambah/mengedit produk, dan menangani pesan error validasi dari Laravel secara otomatis.

---

## TAILWIND CSS

### Penjelasan
Tailwind CSS adalah *utility-first CSS framework* yang menyediakan kelas-kelas utilitas siap pakai (seperti `flex`, `p-4`, `bg-blue-500`, `rounded-lg`) untuk mendesain tampilan langsung di dalam markup JSX/HTML tanpa perlu menulis banyak file CSS terpisah.

### Instalasi
Instal Tailwind CSS bersama plugin Vite-nya (Tailwind v4) atau via PostCSS:
```bash
npm install -D tailwindcss @tailwindcss/vite
```
Tambahkan plugin di `vite.config.js` dan impor Tailwind di `resources/css/app.css`:
```css
@import "tailwindcss";
```

### Penggunaan pada POS Ini
- **Tata Letak Layar Kasir**: Menyusun *layout* responsif dua kolom (daftar produk di kiri, keranjang & panel pembayaran di kanan) menggunakan `grid` dan `flex`.
- **Konsistensi UI**: Menjaga tampilan tombol, kartu produk, badge status stok, tabel data, dan modal tetap seragam dan bersih di seluruh halaman.
- **Responsivitas**: Memastikan aplikasi POS tetap nyaman digunakan di berbagai ukuran layar, mulai dari monitor kasir hingga tablet.