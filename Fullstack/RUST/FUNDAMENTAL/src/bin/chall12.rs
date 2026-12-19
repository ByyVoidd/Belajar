// ============================================================================
// LATIHAN RUST 100 SOAL: GENERICS, TRAITS, TRAIT OBJECTS, ASSOCIATED TYPES
// Format header: // === Soal NNN | Tipe X | Topik | Kesulitan ===
// Tipe 1 = tulis kode sesuai instruksi.
// Tipe 2 = potongan kode error, temukan dan perbaiki error-nya.
// Semua soal berada di dalam komentar; fn main() tetap kosong di bawah.
// Tidak ada kunci jawaban di file ini.
// ============================================================================


// ============================================================================
// BAGIAN MUDAH (Soal 001 - 032)
// ============================================================================

// === Soal 001 | Tipe 1 | Generics | Mudah ===
// Buat fungsi generik `fn identitas<T>(nilai: T) -> T` yang mengembalikan
// nilai yang sama. Panggil dengan angka 42 dan string "Rust", lalu cetak
// masing-masing hasilnya.

// === Soal 002 | Tipe 2 | Generics | Mudah ===
// Perbaiki error kompilasi berikut agar fungsi `identitas` dapat dipakai
// untuk berbagai tipe data.
//
// fn identitas(nilai: T) -> T {
//     nilai
// }
// let a = identitas(5);
// println!("{}", a);

// === Soal 003 | Tipe 1 | Generics | Mudah ===
// Buat struct generik `Kotak<T> { isi: T }`. Buat instance dengan isi 10 (i32)
// dan instance lain dengan isi "halo" (&str). Cetak field isi masing-masing
// (untuk yang &str, cetak string-nya; untuk i32, cetak angka).

// === Soal 004 | Tipe 2 | Generics | Mudah ===
// Perbaiki error kompilasi berikut agar struct `Pasangan` tetap generik dan
// kedua field dapat berisi tipe yang benar.
//
// struct Pasangan<T> {
//     a: T,
//     b: T,
// }
// let p = Pasangan { a: 1, b: "dua" };
// println!("{} {}", p.a, p.b);

// === Soal 005 | Tipe 1 | Generics | Mudah ===
// Buat enum generik `Hasil<T> { Sukses(T), Gagal }`. Buat variabel
// `hasil: Hasil<i32>` berisi `Hasil::Sukses(99)` dan `gagal: Hasil<&str>`
// berisi `Hasil::Gagal`. Tampilkan isi Sukses dengan match dan cetak pesan
// untuk kasus Gagal.

// === Soal 006 | Tipe 2 | Generics | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah anotasi tipe pada `x`.
//
// #[derive(Debug)]
// enum Opsi<T> {
//     Ada(T),
//     Kosong,
// }
// let x: Opsi<i32> = Opsi::Ada("halo");
// println!("{:?}", x);

// === Soal 007 | Tipe 1 | Generics | Mudah ===
// Buat fungsi generik `fn ambil_pertama<T>(data: &[T]) -> Option<&T>` yang
// mengembalikan elemen pertama slice atau None jika slice kosong. Uji dengan
// array `[10, 20, 30]` dan slice kosong `&[][..]` (atau array kosong bertipe
// jelas), lalu tampilkan hasilnya dengan if let.

// === Soal 008 | Tipe 2 | Generics | Mudah ===
// Perbaiki error kompilasi berikut agar fungsi generik dapat mengembalikan
// referensi elemen pertama slice tanpa memindahkan elemen.
//
// fn pertama<T>(data: &[T]) -> Option<&T> {
//     if data.is_empty() {
//         None
//     } else {
//         Some(data[0])
//     }
// }
// let a = [1, 2, 3];
// println!("{:?}", pertama(&a));


// === Soal 009 | Tipe 1 | Traits | Mudah ===
// Buat trait `Suara` dengan method `fn suara(&self) -> &str`. Implementasikan
// trait tersebut untuk struct `Kucing` dan struct `Anjing`. Buat satu instance
// masing-masing, panggil `suara()`, lalu cetak hasilnya.

// === Soal 010 | Tipe 2 | Traits | Mudah ===
// Perbaiki error kompilasi berikut agar `Kucing` memenuhi trait `Suara`.
//
// trait Suara {
//     fn suara(&self) -> &str;
// }
// struct Kucing;
// impl Suara for Kucing {
//     fn suara() -> &str {
//         "meong"
//     }
// }
// let k = Kucing;
// println!("{}", k.suara());

// === Soal 011 | Tipe 1 | Traits | Mudah ===
// Buat trait `Sapaan` dengan method `fn sapa(&self) -> String` yang memiliki
// implementasi default mengembalikan "Halo". Implementasikan trait untuk struct
// `Orang` tanpa meng-override method, dan untuk struct `Robot` dengan override
// yang mengembalikan "Beep". Uji dan cetak hasil `sapa()` keduanya.

// === Soal 012 | Tipe 2 | Traits | Mudah ===
// Perbaiki error kompilasi berikut agar method default `label` dapat memakai
// method `luas` tanpa mengubah nama method.
//
// trait Bentuk {
//     fn luas(&self) -> f64;
// }
// trait Info {
//     fn label(&self) -> String {
//         format!("Luas: {}", self.luas())
//     }
// }
// struct Persegi { sisi: f64 }
// impl Bentuk for Persegi {
//     fn luas(&self) -> f64 { self.sisi * self.sisi }
// }
// impl Info for Persegi {}
// let p = Persegi { sisi: 3.0 };
// println!("{}", p.label());

// === Soal 013 | Tipe 1 | Traits | Mudah ===
// Buat enum `Warna { Merah, Hijau, Biru }`. Buat trait `NamaWarna` dengan
// method `fn nama(&self) -> &str`, lalu implementasikan untuk enum Warna
// menggunakan match. Buat variabel Warna::Hijau, cetak hasil `nama()`.

// === Soal 014 | Tipe 2 | Traits | Mudah ===
// Perbaiki error kompilasi berikut agar implementasi trait `Cetak` untuk
// `Buku` sesuai signature trait.
//
// trait Cetak {
//     fn cetak(&self);
// }
// struct Buku;
// impl Cetak for Buku {
//     fn cetak(self) {
//         println!("buku");
//     }
// }
// let b = Buku;
// b.cetak();

// === Soal 015 | Tipe 1 | Traits | Mudah ===
// Buat trait `Perkalian` dengan method `fn kali(&self, n: i32) -> i32`.
// Implementasikan untuk struct `Angka { nilai: i32 }` yang mengembalikan
// nilai * n. Buat instance Angka { nilai: 7 }, panggil kali(6), lalu cetak.

// === Soal 016 | Tipe 2 | Traits | Mudah ===
// Perbaiki error kompilasi berikut agar hanya ada satu implementasi trait
// `Info` untuk tipe `A` dan semua tetap valid.
//
// trait Info {
//     fn info(&self);
// }
// struct A;
// impl Info for A {
//     fn info(&self) { println!("satu"); }
// }
// impl Info for A {
//     fn info(&self) { println!("dua"); }
// }
// let a = A;
// a.info();


// === Soal 017 | Tipe 1 | Trait Objects | Mudah ===
// Buat trait `Bersuara` dengan method `fn suara(&self) -> &str`. Implementasikan
// untuk struct `Kucing` dan `Anjing`. Buat array berisi referensi `&dyn Bersuara`
// ke satu instance masing-masing, iterasi array, lalu cetak suaranya.

// === Soal 018 | Tipe 2 | Trait Objects | Mudah ===
// Perbaiki error kompilasi berikut agar fungsi `cetak` menerima referensi
// trait object dari `Suara`.
//
// trait Suara {
//     fn suara(&self) -> &str;
// }
// struct Kucing;
// impl Suara for Kucing {
//     fn suara(&self) -> &str { "meong" }
// }
// fn cetak(x: &Suara) {
//     println!("{}", x.suara());
// }
// let k = Kucing;
// cetak(&k);

// === Soal 019 | Tipe 1 | Trait Objects | Mudah ===
// Buat trait `BentukLengkap` dengan method `fn luas(&self) -> f64` dan
// `fn nama(&self) -> &str`. Implementasikan untuk struct `Persegi { sisi: f64 }`
// dan `Lingkaran { radius: f64 }`. Buat array `[Box<dyn BentukLengkap>; 2]`
// berisi kedua bentuk, iterasi dengan indeks, lalu cetak nama dan luasnya.

// === Soal 020 | Tipe 2 | Trait Objects | Mudah ===
// Perbaiki error kompilasi berikut agar `Box<Kucing>` dapat disimpan sebagai
// referensi trait object `Hewan`.
//
// trait Hewan {
//     fn suara(&self) -> String;
// }
// struct Kucing;
// impl Hewan for Kucing {
//     fn suara(&self) -> String { String::from("meong") }
// }
// let h: &dyn Hewan = Box::new(Kucing);
// println!("{}", h.suara());

// === Soal 021 | Tipe 1 | Trait Objects | Mudah ===
// Buat trait `Bangun` dengan method `fn luas(&self) -> f64` dan
// `fn sisi(&self) -> u32`. Implementasikan untuk struct `Persegi { s: u32 }`
// (luas s*s) dan `Segitiga { alas: u32, tinggi: u32 }` (luas alas*tinggi/2).
// Buat array `[&dyn Bangun; 2]`, lalu cetak "bentuk dengan sisi X: luas Y".

// === Soal 022 | Tipe 2 | Trait Objects | Mudah ===
// Perbaiki error kompilasi berikut agar array `daftar` dapat menampung kedua
// tipe hewan tanpa mengubah tipe variabel di dalam elemen.
//
// trait Suara {
//     fn suara(&self) -> &str;
// }
// struct Kucing;
// struct Anjing;
// impl Suara for Kucing {
//     fn suara(&self) -> &str { "meong" }
// }
// impl Suara for Anjing {
//     fn suara(&self) -> &str { "guk" }
// }
// let daftar = [Kucing, Anjing];
// for h in daftar {
//     println!("{}", h.suara());
// }

// === Soal 023 | Tipe 1 | Trait Objects | Mudah ===
// Buat trait `Cetak` dengan method `fn cetak(&self)`. Implementasikan untuk
// struct `Buku { judul: String }` dan struct `Angka { nilai: i32 }`. Buat
// fungsi `fn tampilkan(item: &dyn Cetak)` yang memanggil `item.cetak()`, lalu
// panggil fungsi tersebut dengan instance Buku dan Angka.

// === Soal 024 | Tipe 2 | Trait Objects | Mudah ===
// Perbaiki error kompilasi berikut agar method `nyalakan` dapat dipanggil pada
// referensi trait object tanpa mengubah isi method.
//
// trait Nyalakan {
//     fn nyalakan(&mut self);
// }
// struct Lampu { menyala: bool }
// impl Nyalakan for Lampu {
//     fn nyalakan(&mut self) {
//         self.menyala = true;
//     }
// }
// let l: &dyn Nyalakan = &Lampu { menyala: false };
// l.nyalakan();


// === Soal 025 | Tipe 1 | Associated Types | Mudah ===
// Buat trait `Wadah` dengan associated type `type Isi;` dan method
// `fn ambil(&self) -> Self::Isi`. Implementasikan untuk struct
// `KotakAngka { nilai: i32 }` dengan `type Isi = i32`, lalu buat instance
// berisi 15 dan cetak hasil `ambil()`.

// === Soal 026 | Tipe 2 | Associated Types | Mudah ===
// Perbaiki error kompilasi berikut agar implementasi trait `Wadah` lengkap.
//
// trait Wadah {
//     type Isi;
//     fn ambil(&self) -> Self::Isi;
// }
// struct Kotak;
// impl Wadah for Kotak {
//     fn ambil(&self) -> i32 {
//         5
//     }
// }
// let k = Kotak;
// println!("{}", k.ambil());

// === Soal 027 | Tipe 1 | Associated Types | Mudah ===
// Buat trait `Sumber` dengan `type Output;` dan method `fn baca(&self) -> Self::Output`.
// Implementasikan untuk struct `SumberAngka { angka: i32 }` dengan
// `type Output = i32`, dan struct `SumberTeks { teks: String }` dengan
// `type Output = String`. Panggil `baca()` pada kedua instance dan cetak.

// === Soal 028 | Tipe 2 | Associated Types | Mudah ===
// Perbaiki error kompilasi berikut agar associated type pada impl sesuai
// dengan yang dideklarasikan trait.
//
// trait Sumber {
//     type Output;
//     fn baca(&self) -> Self::Output;
// }
// struct A;
// impl Sumber for A {
//     type Hasil = i32;
//     fn baca(&self) -> Self::Hasil {
//         1
//     }
// }
// let a = A;
// println!("{}", a.baca());

// === Soal 029 | Tipe 1 | Associated Types | Mudah ===
// Buat trait `Pabrik` dengan associated type `type Produk;` dan associated
// function `fn buat() -> Self::Produk`. Implementasikan untuk struct `PabrikMobil`
// dengan `type Produk = String`, di mana `buat` mengembalikan "Mobil baru".
// Panggil `PabrikMobil::buat()` lalu cetak hasilnya.

// === Soal 030 | Tipe 2 | Associated Types | Mudah ===
// Perbaiki error kompilasi berikut agar trait `Wadah` dapat dikompilasi.
//
// trait Wadah {
//     type Isi;
//     fn ambil(&self) -> Isi;
// }
// struct Kotak { nilai: i32 }
// impl Wadah for Kotak {
//     type Isi = i32;
//     fn ambil(&self) -> Isi { self.nilai }
// }
// let k = Kotak { nilai: 8 };
// println!("{}", k.ambil());

// === Soal 031 | Tipe 1 | Associated Types | Mudah ===
// Buat trait `Nilai` dengan `type T;` dan method `fn nilai(&self) -> Self::T`.
// Implementasikan untuk enum `Angka { isi: i32 }` dengan `type T = i32`,
// dan struct `Teks { isi: String }` dengan `type T = String`. Buat satu
// instance masing-masing, panggil `nilai()`, lalu cetak kedua hasil.

// === Soal 032 | Tipe 2 | Associated Types | Mudah ===
// Perbaiki error kompilasi berikut agar method `ambil` mengembalikan nilai
// yang sesuai dengan associated type `Isi`.
//
// trait Wadah {
//     type Isi;
//     fn ambil(&self) -> Self::Isi;
// }
// struct Kotak;
// impl Wadah for Kotak {
//     type Isi = i32;
//     fn ambil(&self) -> Self::Isi {
//         "lima"
//     }
// }
// let k = Kotak;
// println!("{}", k.ambil());


// ============================================================================
// BAGIAN MENENGAH (Soal 033 - 066)
// ============================================================================

// === Soal 033 | Tipe 1 | Generics | Menengah ===
// Buat struct `Pasangan<A, B> { kiri: A, kanan: B }`. Buat associated function
// `fn baru(kiri: A, kanan: B) -> Self` dan method `fn tukar(self) -> Pasangan<B, A>`.
// Buat pasangan `(1, "satu")`, panggil `tukar()`, lalu cetak field kiri dan
// kanan hasilnya.

// === Soal 034 | Tipe 2 | Generics | Menengah ===
// Perbaiki error kompilasi berikut agar method `ambil` dapat dipanggil pada
// `Kotak` dengan tipe generik yang benar.
//
// struct Kotak<T> {
//     isi: T,
// }
// impl Kotak {
//     fn ambil(&self) -> T {
//         self.isi
//     }
// }
// let k = Kotak { isi: 5 };
// println!("{}", k.ambil());

// === Soal 035 | Tipe 1 | Generics | Menengah ===
// Buat fungsi generik `fn maks<T: PartialOrd + Copy>(a: T, b: T) -> T` yang
// mengembalikan nilai terbesar. Uji dengan 10 dan 25 (i32), 2.5 dan 1.5 (f64),
// serta 'a' dan 'z' (char), lalu cetak semua hasilnya.

// === Soal 036 | Tipe 2 | Generics | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi generik dapat membandingkan
// dua nilai tanpa mengubah nama fungsi.
//
// fn lebih_besar<T>(a: T, b: T) -> bool {
//     a > b
// }
// println!("{}", lebih_besar(10, 20));

// === Soal 037 | Tipe 1 | Generics | Menengah ===
// Buat enum generik `Either<A, B> { Kiri(A), Kanan(B) }`. Implementasikan
// method `fn kiri(&self) -> Option<&A>` dan `fn kanan(&self) -> Option<&B>`
// menggunakan match. Uji dengan `Either::Kiri(5)` dan
// `Either::Kanan("teks")`, tampilkan hasil dengan if let.

// === Soal 038 | Tipe 2 | Generics | Menengah ===
// Perbaiki error kompilasi berikut agar method `nilai` dapat mengembalikan
// nilai dari `Hasil<T>` untuk sembarang tipe `T` yang memenuhi syarat aman.
//
// enum Hasil<T> {
//     Ok(T),
//     Err(String),
// }
// impl<T> Hasil<T> {
//     fn nilai(&self) -> T {
//         match self {
//             Hasil::Ok(v) => *v,
//             Hasil::Err(_) => panic!("gagal"),
//         }
//     }
// }
// let h = Hasil::Ok(7);
// println!("{}", h.nilai());

// === Soal 039 | Tipe 1 | Generics | Menengah ===
// Buat fungsi generik dengan const generic:
// `fn panjang_array<const N: usize>(data: [i32; N]) -> usize` yang
// mengembalikan N. Panggil dengan `[1, 2, 3]` dan `[7]`, lalu cetak hasilnya.
// Tidak boleh menggunakan method `len()` untuk menjawab N.

// === Soal 040 | Tipe 2 | Generics | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi const generic dapat menerima
// data yang diberikan tanpa mengubah signature fungsinya.
//
// fn jumlah<const N: usize>(data: [i32; N]) -> i32 {
//     let mut total = 0;
//     for x in data {
//         total += x;
//     }
//     total
// }
// let data = [1, 2, 3];
// let potongan: &[i32] = &data;
// println!("{}", jumlah(potongan));

// === Soal 041 | Tipe 1 | Generics | Menengah ===
// Buat fungsi generik `fn campur<A, B>(a: A, b: B) -> (B, A)` yang
// mengembalikan (b, a). Panggil dengan (1, "satu") dan (true, 2.5), lalu
// destructure tuple hasilnya dan cetak isi masing-masing.


// === Soal 042 | Tipe 1 | Traits | Menengah ===
// Buat trait `Ringkasan` dengan method `fn ringkas(&self) -> String` dan
// method default `fn panjang(&self) -> usize` yang mengembalikan panjang
// hasil `ringkas()`. Implementasikan `ringkas` untuk struct
// `Artikel { judul: String, isi: String }` (misal "judul: isi"). Buat satu
// instance, panggil `ringkas()` dan `panjang()`, lalu cetak keduanya.

// === Soal 043 | Tipe 2 | Traits | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi generik `cetak_luas` dapat
// memanggil method `luas` tanpa mengubah nama trait atau nama method.
//
// trait Area {
//     fn luas(&self) -> f64;
// }
// struct Persegi { s: f64 }
// impl Area for Persegi {
//     fn luas(&self) -> f64 { self.s * self.s }
// }
// fn cetak_luas<T>(b: &T) {
//     println!("{}", b.luas());
// }
// let p = Persegi { s: 4.0 };
// cetak_luas(&p);

// === Soal 044 | Tipe 1 | Traits | Menengah ===
// Buat dua trait: `Nama` dengan `fn nama(&self) -> &str`, dan `Nilai` dengan
// `fn nilai(&self) -> u32`. Implementasikan keduanya untuk struct
// `Produk { nama: String, harga: u32 }`. Buat fungsi generik
// `fn deskripsi<T: Nama + Nilai>(x: &T) -> String` yang mengembalikan format
// "<nama> harganya <nilai>". Uji dengan satu Produk lalu cetak hasilnya.

// === Soal 045 | Tipe 2 | Traits | Menengah ===
// Perbaiki error kompilasi pada where clause berikut agar fungsi `cetak`
// dapat dikompilasi dan dipanggil untuk tipe yang mengimplementasikan `Info`.
//
// trait Info {
//     fn info(&self) -> String;
// }
// fn cetak<T>(x: T)
// where
//     T: Info +
// {
//     println!("{}", x.info());
// }
// struct A;
// impl Info for A {
//     fn info(&self) -> String { String::from("A") }
// }
// cetak(A);

// === Soal 046 | Tipe 1 | Traits | Menengah ===
// Buat fungsi generik `fn cetak_semua<T>(data: &[T]) where T: std::fmt::Display`
// yang mencetak setiap elemen slice dengan `println!("{}", ...)`. Uji dengan
// array `[1, 2, 3]` dan array `["a", "b"]`, lalu panggil fungsi tersebut.

// === Soal 047 | Tipe 2 | Traits | Menengah ===
// Perbaiki error kompilasi berikut agar `buat` dapat mengembalikan tipe yang
// mengimplementasikan `Suara` untuk kedua nilai boolean. Jangan ubah perilaku
// pemilihan Kucing/Anjing.
//
// trait Suara {
//     fn suara(&self) -> &str;
// }
// struct Kucing;
// struct Anjing;
// impl Suara for Kucing {
//     fn suara(&self) -> &str { "meong" }
// }
// impl Suara for Anjing {
//     fn suara(&self) -> &str { "guk" }
// }
// fn buat(pakai_kucing: bool) -> impl Suara {
//     if pakai_kucing {
//         Kucing
//     } else {
//         Anjing
//     }
// }
// println!("{}", buat(true).suara());

// === Soal 048 | Tipe 1 | Traits | Menengah ===
// Buat trait `Sapaan` dengan method `fn sapa(&self) -> String`. Buat struct
// `Orang { nama: String }` dan implementasikan trait tersebut sehingga
// mengembalikan "Halo, <nama>". Buat fungsi `fn buat_orang(nama: &str) -> impl Sapaan`
// yang membuat Orang dari nama. Panggil fungsinya dengan "Rina" lalu cetak
// `sapa()` dari hasilnya.

// === Soal 049 | Tipe 2 | Traits | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi generik `cetak` dapat
// menampilkan nilai apa pun yang bisa diformat dengan `{}`.
//
// fn cetak<T>(nilai: T) {
//     println!("{}", nilai);
// }
// cetak(10);
// cetak("halo");


// === Soal 050 | Tipe 1 | Trait Objects | Menengah ===
// Buat trait `Pembayaran` dengan method `fn bayar(&self, jumlah: u32) -> bool`.
// Implementasikan untuk struct `Tunai { saldo: u32 }` (true jika saldo cukup
// lalu kurangi? karena &self, cukup kembalikan saldo >= jumlah) dan
// `Kartu { limit: u32 }` (limit >= jumlah). Buat fungsi
// `fn proses(p: &dyn Pembayaran, jumlah: u32)` yang mencetak "berhasil" atau
// "gagal". Buat array `[&dyn Pembayaran; 2]` berisi kedua struct, lalu panggil
// `proses` untuk masing-masing dengan jumlah 50000.

// === Soal 051 | Tipe 2 | Trait Objects | Menengah ===
// Perbaiki error kompilasi berikut agar `Counter` dapat bertambah lewat trait
// object tanpa mengubah isi method `tambah`.
//
// trait Penghitung {
//     fn tambah(&mut self);
// }
// struct Counter { n: i32 }
// impl Penghitung for Counter {
//     fn tambah(&mut self) {
//         self.n += 1;
//     }
// }
// let c: Box<dyn Penghitung> = Box::new(Counter { n: 0 });
// c.tambah();
// println!("ok");

// === Soal 052 | Tipe 1 | Trait Objects | Menengah ===
// Buat trait `Bangun` dengan `fn luas(&self) -> f64` dan `fn nama(&self) -> &str`.
// Implementasikan untuk struct `Persegi { sisi: f64 }` dan `Lingkaran { r: f64 }`.
// Buat array `[Box<dyn Bangun>; 2]` berisi keduanya, lalu iterasi dengan indeks
// dan cetak "nama: luas" untuk setiap elemen (luas boleh 3.14 * r * r).

// === Soal 053 | Tipe 2 | Trait Objects | Menengah ===
// Perbaiki error kompilasi berikut agar trait `Formatter` dapat dipakai sebagai
// trait object tanpa mengubah perilaku format nilai.
//
// trait Formatter {
//     fn format<T: std::fmt::Display>(&self, x: T) -> String;
// }
// struct Sederhana;
// impl Formatter for Sederhana {
//     fn format<T: std::fmt::Display>(&self, x: T) -> String {
//         x.to_string()
//     }
// }
// let f: &dyn Formatter = &Sederhana;
// println!("{}", f.format(10));

// === Soal 054 | Tipe 1 | Trait Objects | Menengah ===
// Buat trait `Hewan` dengan method `fn suara(&self) -> String`. Implementasikan
// untuk struct `Kucing` ("meong") dan `Anjing` ("guk"). Buat fungsi
// `fn semua_suara(daftar: &[Box<dyn Hewan>])` yang mencetak suara setiap hewan
// dalam slice menggunakan loop with index. Buat array berisi kedua Box, lalu
// panggil fungsinya.

// === Soal 055 | Tipe 2 | Trait Objects | Menengah ===
// Perbaiki error kompilasi berikut agar trait object dapat disimpan dalam
// variabel dan method `suara` dapat dipanggil.
//
// trait Suara {
//     fn suara(&self) -> &str;
// }
// struct Kucing;
// impl Suara for Kucing {
//     fn suara(&self) -> &str { "meong" }
// }
// let h: dyn Suara = Kucing;
// println!("{}", h.suara());

// === Soal 056 | Tipe 1 | Trait Objects | Menengah ===
// Buat trait `Laporan` dengan method `fn isi(&self) -> String` dan method
// default `fn cetak(&self)` yang mencetak "Laporan: <isi>". Implementasikan
// `isi` untuk struct `Harian` dan `Bulanan`. Buat array `[&dyn Laporan; 2]`
// berisi keduanya, lalu iterasi dan panggil `cetak()` pada setiap elemen.

// === Soal 057 | Tipe 2 | Trait Objects | Menengah ===
// Perbaiki error kompilasi berikut agar `Bandingkan` dapat dijadikan trait
// object tanpa mengubah tujuan method `banding` (membandingkan dua angka).
//
// trait Bandingkan {
//     fn banding(&self, lain: &Self) -> bool;
// }
// struct Angka(i32);
// impl Bandingkan for Angka {
//     fn banding(&self, lain: &Self) -> bool {
//         self.0 == lain.0
//     }
// }
// let a = Angka(1);
// let obj: &dyn Bandingkan = &a;
// println!("{}", obj.banding(&a));

// === Soal 058 | Tipe 1 | Trait Objects | Menengah ===
// Buat trait `Mesin` dengan method `fn nyalakan(&self) -> String`. Implementasikan
// untuk struct `Mobil { nama: String }` (mengembalikan "<nama>: vroom") dan
// `Kipas { merek: String }` (mengembalikan "<merek>: berputar"). Buat fungsi
// `fn jalankan(m: &dyn Mesin) -> String` yang mengembalikan hasil nyalakan
// dengan awalan "Menjalankan ". Panggil dengan kedua struct dan cetak hasilnya.


// === Soal 059 | Tipe 1 | Associated Types | Menengah ===
// Buat trait `Iterasi` dengan `type Item;` dan method
// `fn berikut(&mut self) -> Option<Self::Item>`. Implementasikan untuk struct
// `Counter { sekarang: u32, maks: u32 }` dengan `type Item = u32`, di mana
// `berikut` mengembalikan Some(sekarang) lalu menaikkan sekarang selama
// sekarang < maks, dan None jika sudah mencapai maks. Buat Counter maks 4,
// panggil berulang dengan loop dan if let, kumpulkan/cetak nilainya.

// === Soal 060 | Tipe 2 | Associated Types | Menengah ===
// Perbaiki error kompilasi berikut agar `Kotak` mengimplementasikan trait
// dengan benar dan pemanggilan method `isi` tetap berhasil.
//
// trait Wadah<Isi> {
//     fn isi(&self) -> Isi;
// }
// struct Kotak;
// impl Wadah for Kotak {
//     type Isi = i32;
//     fn isi(&self) -> i32 { 5 }
// }
// let k = Kotak;
// println!("{}", k.isi());

// === Soal 061 | Tipe 1 | Associated Types | Menengah ===
// Buat trait `Pemetaan` dengan `type Input;`, `type Output;`, dan method
// `fn petakan(&self, x: Self::Input) -> Self::Output`. Implementasikan untuk
// struct `Ganda` dengan `type Input = i32; type Output = i32;` (x * 2), dan
// struct `PanjangTeks` dengan `type Input = String; type Output = usize;`
// (mengembalikan `x.len()`). Uji keduanya dan cetak hasilnya.

// === Soal 062 | Tipe 2 | Associated Types | Menengah ===
// Perbaiki error kompilasi berikut agar method `pertama` mengembalikan
// `Option` dengan tipe elemen yang sesuai, tanpa mengubah array di struct.
//
// trait Wadah {
//     type Isi;
//     fn pertama(&self) -> Option<Self::Isi>;
// }
// struct Daftar {
//     data: [i32; 3],
// }
// impl Wadah for Daftar {
//     type Isi = i32;
//     fn pertama(&self) -> Option<Self::Isi> {
//         Some(&self.data[0])
//     }
// }
// let d = Daftar { data: [1, 2, 3] };
// println!("{:?}", d.pertama());

// === Soal 063 | Tipe 1 | Associated Types | Menengah ===
// Buat trait `Akumulator` dengan `type Jumlah;` serta method
// `fn tambah(&mut self, x: Self::Jumlah)` dan `fn total(&self) -> Self::Jumlah`.
// Implementasikan untuk struct `Penjumlah { nilai: i32 }` dengan
// `type Jumlah = i32` (tambah menambah nilai, total mengembalikan nilai).
// Buat Penjumlah { nilai: 0 }, tambah 5 dan 7, lalu cetak totalnya.

// === Soal 064 | Tipe 2 | Associated Types | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi generik `info` dapat mencetak
// hasil `panjang()` tanpa mengubah nama trait atau method.
//
// trait Panjang {
//     type Satuan;
//     fn panjang(&self) -> Self::Satuan;
// }
// struct Garis { cm: u32 }
// impl Panjang for Garis {
//     type Satuan = u32;
//     fn panjang(&self) -> u32 { self.cm }
// }
// fn info<T: Panjang>(x: &T) {
//     println!("{}", x.panjang());
// }
// let g = Garis { cm: 10 };
// info(&g);

// === Soal 065 | Tipe 1 | Associated Types | Menengah ===
// Buat trait `Pilihan` dengan `type T;` dan method
// `fn ambil(&self) -> Option<&Self::T>`. Implementasikan untuk struct
// `SatuAngka { nilai: i32 }` dengan `type T = i32`, dan struct
// `SatuTeks { teks: String }` dengan `type T = String`. Buat satu instance
// masing-masing, panggil `ambil()`, lalu tampilkan dengan if let.

// === Soal 066 | Tipe 2 | Associated Types | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi generik `buat` dapat memakai
// associated type dari `Wadah` dan memanggil method `item`.
//
// trait Wadah {
//     type Item;
//     fn item(&self) -> Self::Item;
// }
// struct K { n: i32 }
// impl Wadah for K {
//     type Item = i32;
//     fn item(&self) -> Self::Item { self.n }
// }
// fn buat<W>(w: &W) -> W::Item {
//     w.item()
// }
// let k = K { n: 9 };
// println!("{}", buat(&k));


// ============================================================================
// BAGIAN SULIT (Soal 067 - 100)
// ============================================================================

// === Soal 067 | Tipe 1 | Generics | Sulit ===
// Buat fungsi generik `fn rata_rata<T, const N: usize>(data: [T; N]) -> f64`
// dengan batas `T: Into<f64> + Copy`. Jumlahkan semua elemen (konversi ke f64
// dengan `.into()`), lalu bagi dengan `N as f64`. Panggil dengan `[1, 2, 3, 4]`
// (i32) dan `[1.5, 2.5]` (f64), lalu cetak rata-ratanya.

// === Soal 068 | Tipe 2 | Generics | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi generik `tukar` dapat menukar
// dua elemen slice untuk semua tipe `T` tanpa menambah batasan Copy.
//
// fn tukar<T>(data: &mut [T], i: usize, j: usize) {
//     let sementara = data[i];
//     data[i] = data[j];
//     data[j] = sementara;
// }
// let mut nama = [String::from("Ani"), String::from("Budi")];
// tukar(&mut nama, 0, 1);
// println!("{:?}", nama);

// === Soal 069 | Tipe 1 | Generics | Sulit ===
// Buat enum generik `Pohon<T> { Daun(T), Cabang(Box<Pohon<T>>, Box<Pohon<T>>) }`.
// Implementasikan method `fn jumlah_daun(&self) -> usize` (Daun -> 1, Cabang ->
// jumlah daun kiri + kanan) dan `fn daun_kiri(&self) -> &T` (menelusuri anak
// kiri hingga menemukan Daun dan mengembalikan referensinya). Buat pohon
// `Cabang(Box::new(Daun(10)), Box::new(Cabang(Box::new(Daun(20)), Box::new(Daun(30)))))`,
// lalu cetak jumlah daun dan daun paling kiri.

// === Soal 070 | Tipe 2 | Generics | Sulit ===
// Perbaiki error kompilasi berikut agar enum generik rekursif ini memiliki
// ukuran yang diketahui saat kompilasi.
//
// enum Pohon<T> {
//     Daun(T),
//     Cabang(Pohon<T>, Pohon<T>),
// }
// let p: Pohon<i32> = Pohon::Daun(1);
// println!("ok");

// === Soal 071 | Tipe 1 | Generics | Sulit ===
// Buat struct generik `Pasangan<T> where T: PartialOrd + Copy { a: T, b: T }`.
// Implementasikan associated function `fn baru(a: T, b: T) -> Self`, method
// `fn maks(&self) -> T` dan `fn kecil(&self) -> T` yang mengembalikan nilai
// terbesar/terkecil. Uji dengan (10, 4) dan ('z', 'a'), lalu cetak hasilnya.

// === Soal 072 | Tipe 2 | Generics | Sulit ===
// Perbaiki error kompilasi berikut agar program dapat berjalan dan
//
// trait Info {
//     fn info(&self) -> String;
// }
// impl<T> Info for T {
//     fn info(&self) -> String {
//         String::from("umum")
//     }
// }
// impl Info for i32 {
//     fn info(&self) -> String {
//         String::from("angka")
//     }
// }
// println!("{}", 5.info());

// === Soal 073 | Tipe 1 | Generics | Sulit ===
// Buat struct generik `HasilOperasi<T> { nilai: Option<T>, pesan: String }`.
// Buat associated function `fn sukses(nilai: T) -> Self` (pesan "ok") dan
// `fn gagal(pesan: &str) -> Self` (nilai None). Buat method
// `fn nilai(&self) -> Option<&T>` dan `fn pesan(&self) -> &str`. Uji dengan
// `HasilOperasi::sukses(42)` dan `HasilOperasi::<i32>::gagal("error")`;
// tampilkan nilai dengan if let dan cetak pesan.

// === Soal 074 | Tipe 2 | Generics | Sulit ===
// Perbaiki error kompilasi berikut agar semua method pada `Kotak<T>` dapat
// dikompilasi dan dipanggil.
//
// struct Kotak<T> {
//     isi: T,
// }
// impl Kotak<T> {
//     fn tukar<U>(self, u: U) -> Kotak<U> {
//         Kotak { isi: u }
//     }
// }
// let k = Kotak { isi: 5 };
// let k2 = k.tukar("halo");
// println!("{}", k2.isi);


// === Soal 075 | Tipe 1 | Traits | Sulit ===
// Buat trait `Prioritas` dengan method `fn prioritas(&self) -> u8`.
// Implementasikan untuk struct `Tugas { nama: String, level: u8 }` (kembalikan
// level) dan `Acara { penting: bool }` (true -> 10, false -> 1). Buat fungsi
// generik `fn pilih_terbaik<T: Prioritas>(daftar: &[T]) -> Option<&T>` yang
// mengembalikan referensi elemen dengan prioritas tertinggi atau None jika
// slice kosong. Uji dengan array Tugas dan array Acara, tampilkan nama/status
// terbaik memakai if let.

// === Soal 076 | Tipe 2 | Traits | Sulit ===
// Perbaiki error kompilasi berikut agar pemanggilan method `a` tidak ambigu
// dan tetap mencetak "satu" dari trait A.
//
// trait A {
//     fn a(&self) -> i32;
// }
// trait B {
//     fn a(&self) -> i32;
// }
// struct S;
// impl A for S {
//     fn a(&self) -> i32 { 1 }
// }
// impl B for S {
//     fn a(&self) -> i32 { 2 }
// }
// let s = S;
// println!("{}", s.a());

// === Soal 077 | Tipe 1 | Traits | Sulit ===
// Buat trait `Kumpulan` dengan `type Item;`, method
// `fn dorong(&mut self, item: Self::Item) -> bool` (false jika penuh), dan
// `fn ambil(&mut self) -> Option<Self::Item>` (mengambil dari depan dan
// menggeser sisa elemen). Implementasikan untuk struct
// `Antrean { data: [Option<i32>; 3], panjang: usize }` dengan `type Item = i32`.
// Uji: dorong 10, 20, 30, 40 (yang keempat harus false), ambil 2 kali,
// lalu cetak sisa elemen (yang tidak None) dan panjang antrean.

// === Soal 078 | Tipe 2 | Traits | Sulit ===
// Perbaiki error kompilasi berikut agar pemanggilan method `f` jelas dan
// program mencetak sesuai implementasi untuk tipe `S`.
//
// trait X {
//     fn f(&self) -> String;
// }
// trait Y {
//     fn f(&self) -> String;
// }
// struct S;
// impl X for S {
//     fn f(&self) -> String { String::from("X") }
// }
// impl Y for S {
//     fn f(&self) -> String { String::from("Y") }
// }
// fn pakai<T: X + Y>(x: &T) -> String {
//     x.f()
// }
// let s = S;
// println!("{}", pakai(&s));

// === Soal 079 | Tipe 1 | Traits | Sulit ===
// Buat trait `Transformer` dengan method `fn ubah(&self, x: i32) -> i32`.
// Implementasikan untuk struct `Tambah { delta: i32 }` (x + delta) dan
// `LipatGanda` (x * 2). Buat fungsi generik
// `fn terapkan_semua<T: Transformer>(t: &T, data: &mut [i32])` yang mengubah
// setiap elemen slice dengan `t.ubah(...)`. Uji dengan array `[1, 2, 3]`
// memakai Tambah { delta: 10 }, cetak array setelah diubah.

// === Soal 080 | Tipe 2 | Traits | Sulit ===
// Perbaiki error kompilasi berikut agar program dapat berjalan dan
// `tampil(a)` menghasilkan "A".
//
// trait Info {
//     fn info(&self) -> String;
// }
// fn tampil<T>(x: T) -> String
// where
//     T: Info,
// {
//     x.info()
// }
// struct A;
// let a = A;
// println!("{}", tampil(a));

// === Soal 081 | Tipe 1 | Traits | Sulit ===
// Buat trait `Pengurutan` dengan method `fn lebih_kecil(&self, lain: &Self) -> bool`.
// Implementasikan untuk struct `Nilai { angka: i32 }` (membandingkan angka).
// Buat fungsi generik `fn urutkan<T: Pengurutan + Clone>(data: &mut [T])` yang
// mengurutkan slice secara menaik memakai bubble sort (loop bersarang, tukar
// dengan slice swap atau Clone). Uji dengan array `[Nilai{angka:3}, Nilai{angka:1}, Nilai{angka:2}]`,
// lalu cetak urutan angkanya.

// === Soal 082 | Tipe 2 | Traits | Sulit ===
// Perbaiki error kompilasi berikut agar implementasi `Operasi` untuk `K`
// sesuai dengan signature trait.
//
// trait Operasi {
//     fn hitung(&self) -> i32;
// }
// struct K;
// impl Operasi for K {
//     fn hitung(&self) -> i64 {
//         42
//     }
// }
// let k = K;
// println!("{}", k.hitung());

// === Soal 083 | Tipe 2 | Traits | Sulit ===
// Perbaiki error kompilasi berikut agar `Suhu` dapat dikonversi ke f64 dan
// i32 lewat trait `Konversi`, tanpa mengubah implementasi f64 yang sudah ada.
//
// trait Konversi<T> {
//     fn konversi(&self) -> T;
// }
// struct Suhu { celsius: f64 }
// impl Konversi<f64> for Suhu {
//     fn konversi(&self) -> f64 { self.celsius }
// }
// let s = Suhu { celsius: 36.6 };
// let f: f64 = s.konversi();
// let i: i32 = s.konversi();
// println!("{} {}", f, i);

// === Soal 084 | Tipe 1 | Trait Objects | Sulit ===
// Buat trait `Komponen` dengan method `fn harga(&self) -> u32` dan
// `fn nama(&self) -> &str`. Implementasikan untuk struct `Produk { nama: String, harga: u32 }`
// dan `Jasa { nama: String, tarif: u32 }`. Buat struct
// `Paket { isi: [Box<dyn Komponen>; 2] }` dengan method
// `fn total(&self) -> u32` (jumlah harga semua komponen) dan
// `fn cetak_daftar(&self)` (mencetak nama dan harga tiap komponen). Buat satu
// Paket berisi Produk dan Jasa, lalu cetak total dan daftarnya.

// === Soal 085 | Tipe 2 | Trait Objects | Sulit ===
// Perbaiki error kompilasi berikut agar array `daftar` dapat menampung kedua
// bangun yang berbeda tanpa mengubah isi atau bentuk tiap bangun.
//
// trait Bangun {
//     fn luas(&self) -> f64;
// }
// struct Persegi(f64);
// struct Lingkaran(f64);
// impl Bangun for Persegi {
//     fn luas(&self) -> f64 { self.0 * self.0 }
// }
// impl Bangun for Lingkaran {
//     fn luas(&self) -> f64 { 3.14 * self.0 * self.0 }
// }
// let daftar = [Box::new(Persegi(2.0)), Box::new(Lingkaran(3.0))];
// println!("{}", daftar[0].luas());

// === Soal 086 | Tipe 1 | Trait Objects | Sulit ===
// Buat trait `Laporan` dengan method `fn nama(&self) -> &str` dan method
// default `fn cetak(&self)` yang mencetak "Laporan: <nama>". Implementasikan
// `nama` untuk struct `Harian` dan `Mingguan`. Buat array `[&dyn Laporan; 2]`
// berisi instance keduanya, iterasi, lalu panggil `cetak()` pada tiap elemen.
// Tambahkan juga satu struct `Kosong` yang meng-override `cetak` untuk
// mencetak "Tidak ada laporan", dan masukkan ke array `&dyn Laporan` terpisah
// berukuran 3, lalu iterasi ulang.

// === Soal 087 | Tipe 2 | Trait Objects | Sulit ===
// Perbaiki error kompilasi berikut agar `Kotak` dapat disimpan sebagai trait
// object `Box<dyn Wadah>` dengan associated type `Isi` yang sudah ditentukan.
//
// trait Wadah {
//     type Isi;
//     fn isi(&self) -> Self::Isi;
// }
// struct Kotak(i32);
// impl Wadah for Kotak {
//     type Isi = i32;
//     fn isi(&self) -> Self::Isi { self.0 }
// }
// let w: Box<dyn Wadah> = Box::new(Kotak(5));
// println!("{}", w.isi());

// === Soal 088 | Tipe 1 | Trait Objects | Sulit ===
// Buat trait `Penghitung` dengan method `fn tambah(&mut self)` dan
// `fn nilai(&self) -> i32`. Implementasikan untuk struct `Satu { n: i32 }`
// (tambah +1) dan `Dua { n: i32 }` (tambah +2). Buat fungsi
// `fn dorong(p: &mut dyn Penghitung, kali: u32)` yang memanggil `tambah()`
// sebanyak kali. Buat instance Satu dan Dua, panggil `dorong` dengan 3 untuk
// Satu dan 2 untuk Dua, lalu cetak nilai akhir keduanya.

// === Soal 089 | Tipe 2 | Trait Objects | Sulit ===
// Perbaiki error kompilasi berikut agar method `nama` tetap bisa dipanggil
// lewat trait object tanpa mengubah perilaku struct `Pabrik`.
//
// trait Pabrikan {
//     fn buat() -> String;
//     fn nama(&self) -> &str;
// }
// struct Pabrik;
// impl Pabrikan for Pabrik {
//     fn buat() -> String {
//         String::from("produk")
//     }
//     fn nama(&self) -> &str {
//         "Pabrik A"
//     }
// }
// let p: &dyn Pabrikan = &Pabrik;
// println!("{} {}", p.nama(), p.buat());

// === Soal 090 | Tipe 1 | Trait Objects | Sulit ===
// Buat trait `Diskon` dengan method `fn potong(&self, harga: u32) -> u32`.
// Implementasikan untuk struct `Persen { persen: u32 }` (harga - harga*persen/100)
// dan `Tetap { potongan: u32 }` (harga - potongan; jika harga < potongan
// hasilnya 0). Buat fungsi `fn pilih_diskon(pakai_persen: bool) -> Box<dyn Diskon>`
// yang mengembalikan Box::new(Persen { persen: 10 }) atau Box::new(Tetap { potongan: 5000 }).
// Panggil untuk true dan false, lalu cetak hasil potong(100000) masing-masing.

// === Soal 091 | Tipe 2 | Trait Objects | Sulit ===
// Perbaiki error kompilasi berikut agar `Sesi` dapat dipakai lewat trait
// object dan method `tutup` tetap mengembalikan String "tutup".
//
// trait Tutup {
//     fn tutup(self) -> String;
// }
// struct Sesi;
// impl Tutup for Sesi {
//     fn tutup(self) -> String {
//         String::from("tutup")
//     }
// }
// let daftar: [Box<dyn Tutup>; 1] = [Box::new(Sesi)];
// for d in daftar {
//     println!("{}", d.tutup());
// }


// === Soal 092 | Tipe 1 | Associated Types | Sulit ===
// Buat trait `Akumulasi` dengan `type Item;` dan method
// `fn total(&self) -> Self::Item`. Implementasikan untuk struct
// `Keranjang { harga: [u32; 4] }` dengan `type Item = u32` (jumlah semua harga).
// Buat fungsi generik `fn cetak_total<A>(a: &A) where A: Akumulasi, A::Item: std::fmt::Display`
// yang mencetak hasil total. Buat satu instance Keranjang berisi
// `[1000, 2000, 3000, 500]`, panggil `cetak_total`, lalu cetak juga total
// secara langsung.

// === Soal 093 | Tipe 2 | Associated Types | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi generik `cetak` dapat mencetak
// hasil `ambil()` untuk semua tipe yang mengimplementasikan `Wadah`.
//
// trait Wadah {
//     type Item;
//     fn ambil(&self) -> Self::Item;
// }
// struct K;
// impl Wadah for K {
//     type Item = i32;
//     fn ambil(&self) -> Self::Item { 1 }
// }
// fn cetak<W: Wadah>(w: &W) {
//     println!("{}", w.ambil());
// }
// cetak(&K);

// === Soal 094 | Tipe 1 | Associated Types | Sulit ===
// Buat trait `Peta` dengan `type Masukan;`, `type Keluaran;`, dan method
// `fn jalankan(&self, x: Self::Masukan) -> Self::Keluaran`. Implementasikan
// untuk struct `GandaKali` (`Masukan = i32`, `Keluaran = i32`, hasil x * 2)
// dan struct `KeHuruf` (`Masukan = i32`, `Keluaran = char`, hasil 'a' jika x
// genap dan 'b' jika ganjil). Buat fungsi generik
// `fn proses<P: Peta>(p: &P, x: P::Masukan) -> P::Keluaran` yang memanggil
// `jalankan`. Uji kedua struct dan cetak hasilnya.

// === Soal 095 | Tipe 2 | Associated Types | Sulit ===
// Perbaiki error kompilasi berikut agar associated type `Item` pada impl
// sesuai dengan nilai yang dikembalikan method `item`.
//
// trait Wadah {
//     type Item;
//     fn item(&self) -> Self::Item;
// }
// struct Kotak {
//     nilai: i32,
// }
// impl Wadah for Kotak {
//     type Item = String;
//     fn item(&self) -> Self::Item {
//         self.nilai
//     }
// }
// let k = Kotak { nilai: 7 };
// println!("{}", k.item());

// === Soal 096 | Tipe 1 | Associated Types | Sulit ===
// Buat trait `Statistik` dengan associated type `type Nilai: PartialOrd + Copy;`,
// method wajib `fn data(&self) -> [Self::Nilai; 4]`, dan method default
// `fn maks(&self) -> Self::Nilai` yang mencari nilai terbesar di array hasil
// `data()` menggunakan loop. Implementasikan untuk struct `Ints { isi: [i32; 4] }`
// dengan `type Nilai = i32` dan `Floats { isi: [f64; 4] }` dengan
// `type Nilai = f64`. Uji keduanya dan cetak hasil `maks()`.

// === Soal 097 | Tipe 2 | Associated Types | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi generik `lakukan` dapat
// memanggil `ubah` lewat associated type `Output`.
//
// trait Konversi {
//     type Output;
//     fn ubah(&self) -> Self::Output;
// }
// struct Angka(i32);
// impl Konversi for Angka {
//     type Output = i32;
//     fn ubah(&self) -> Self::Output { self.0 * 10 }
// }
// fn lakukan<T>(x: &T) -> T::Output {
//     x.ubah()
// }
// let a = Angka(3);
// println!("{}", lakukan(&a));


// === Soal 098 | Tipe 1 | Associated Types | Sulit ===
// Buat trait `Koleksi` dengan `type Item;` dan method
// `fn pertama(&self) -> Option<&Self::Item>`. Implementasikan untuk struct
// `Daftar { data: [i32; 3] }` dengan `type Item = i32` (mengembalikan elemen
// pertama array atau None jika kosong), dan struct `SatuNama { nama: String }`
// dengan `type Item = String` (mengembalikan Some(&self.nama)). Uji keduanya,
// tampilkan hasilnya dengan if let, lalu tulis komentar singkat mengapa
// associated type cocok di sini dibandingkan parameter generik pada trait.

// === Soal 099 | Tipe 2 | Associated Types | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi generik `jalankan` dapat
// menerima argumen dengan tipe yang sesuai associated type `Masukan` milik
// `KaliDua`.
//
// trait Proses {
//     type Masukan;
//     type Hasil;
//     fn proses(&self, x: Self::Masukan) -> Self::Hasil;
// }
// struct KaliDua;
// impl Proses for KaliDua {
//     type Masukan = i32;
//     type Hasil = i32;
//     fn proses(&self, x: i32) -> i32 { x * 2 }
// }
// fn jalankan<P: Proses>(p: &P, x: P::Masukan) -> P::Hasil {
//     p.proses(x)
// }
// let k = KaliDua;
// println!("{}", jalankan(&k, "lima"));

// === Soal 100 | Tipe 2 | Associated Types | Sulit ===
// Perbaiki error kompilasi berikut agar `Suhu` dapat dikonversi ke f64 dan i32
// lewat trait `Konversi`, dengan dua implementasi berbeda yang tidak konflik.
//
// trait Konversi<T> {
//     fn konversi(&self) -> T;
// }
// struct Suhu(f64);
// impl Konversi<f64> for Suhu {
//     fn konversi(&self) -> f64 { self.0 }
// }
// impl Konversi<f64> for Suhu {
//     fn konversi(&self) -> i32 { self.0 as i32 }
// }
// let s = Suhu(36.6);
// let f: f64 = s.konversi();
// let i: i32 = s.konversi();
// println!("{} {}", f, i);

fn main() {}
