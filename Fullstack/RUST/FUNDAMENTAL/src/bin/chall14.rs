// ============================================================================
// LATIHAN RUST 100 SOAL: TYPE COERCION, FROM & INTO, PANIC!, RESULT<T, E>
// Format header: // === Soal NNN | Tipe X | Topik | Kesulitan ===
// Tipe 1 = tulis kode sesuai instruksi.
// Tipe 2 = potongan kode error, temukan dan perbaiki error-nya.
// Semua soal berada di dalam komentar; fn main() tetap kosong di bawah.
// Tidak ada kunci jawaban di file ini.
// ============================================================================


// ============================================================================
// BAGIAN MUDAH (Soal 001 - 032)
// ============================================================================

// ============================================================================
// BAGIAN MUDAH: TYPE COERCION (Soal 001 - 008)
// ============================================================================

// === Soal 001 | Tipe 1 | Type Coercion | Mudah ===
// Buat `let a: i32 = 10;`. Konversi ke f64 dengan `as` dan simpan di `b`.
// Buat `let c = 3.99_f64 as i32;`. Cetak `b` dan `c`, lalu tulis komentar
// singkat apa yang terjadi pada bagian desimal `c`.

// === Soal 002 | Tipe 2 | Type Coercion | Mudah ===
// Perbaiki error kompilasi berikut agar nilai i32 dapat disimpan ke variabel
// bertipe i64 dengan konversi eksplisit.
//
// let a: i32 = 10;
// let b: i64 = a;
// println!("{}", b);

// === Soal 003 | Tipe 1 | Type Coercion | Mudah ===
// Buat fungsi `fn panjang(s: &str) -> usize` yang mengembalikan `s.len()` dan
// `fn jumlah(v: &[i32]) -> i32` yang menjumlahkan slice. Buat String
// `nama = String::from("Rust")` dan vector `angka = vec![1, 2, 3]`. Panggil
// kedua fungsi dengan `&nama` dan `&angka` (biarkan deref coercion bekerja),
// lalu cetak hasilnya.

// === Soal 004 | Tipe 2 | Type Coercion | Mudah ===
// Perbaiki error kompilasi berikut agar String dapat dipakai oleh fungsi
// yang menerima `&str`.
//
// fn sapa(nama: &str) {
//     println!("Halo, {}", nama);
// }
// let s = String::from("Ani");
// sapa(s);

// === Soal 005 | Tipe 1 | Type Coercion | Mudah ===
// Buat `let besar: i32 = 300;` lalu konversi ke u8 dengan `as` ke variabel
// `kecil` dan cetak. Buat juga `let negatif: i32 = -1;` lalu konversi ke u8
// dengan `as` ke variabel `pembungkus` dan cetak. Jelaskan dalam komentar
// mengapa hasilnya demikian.

// === Soal 006 | Tipe 2 | Type Coercion | Mudah ===
// Perbaiki error kompilasi berikut dan cetak hasil konversi nilai 300 ke u8
// dengan aman sesuai aturan cast Rust.
//
// let x: u8 = 300;
// println!("{}", x);

// === Soal 007 | Tipe 1 | Type Coercion | Mudah ===
// Buat `let huruf = 'A';`. Konversi ke u8 dengan `as` ke `kode` lalu cetak.
// Konversi `kode` kembali ke char dengan `as` ke `balik` lalu cetak. Buat
// juga `let b = 66u8 as char;` lalu cetak `b`.

// === Soal 008 | Tipe 2 | Type Coercion | Mudah ===
// Perbaiki error kompilasi berikut agar menghasilkan karakter 'A' dari kode
// angka 65.
//
// let x = 65 as char;
// println!("{}", x);


// ============================================================================
// BAGIAN MUDAH: FROM & INTO (Soal 009 - 016)
// ============================================================================

// === Soal 009 | Tipe 1 | From & Into | Mudah ===
// Buat struct `Nama { isi: String }`. Implementasikan `From<&str>` untuk Nama
// yang mengisi field `isi` dengan `s.to_string()`. Buat `n1 = Nama::from("Budi")`
// dan `n2: Nama = "Siti".into();`, lalu cetak `n1.isi` dan `n2.isi`.

// === Soal 010 | Tipe 2 | From & Into | Mudah ===
// Perbaiki error kompilasi berikut agar konversi dari i32 ke Suhu valid.
//
// struct Suhu {
//     celsius: f64,
// }
// impl From<i32> for Suhu {
//     fn from(nilai: i32) -> Suhu {
//         nilai as f64
//     }
// }
// let s = Suhu::from(30);
// println!("{}", s.celsius);

// === Soal 011 | Tipe 1 | From & Into | Mudah ===
// Buat tuple struct `Meter(f64)`. Implementasikan `From<i32>` untuk Meter.
// Buat `let m: Meter = 5.into();` lalu cetak `m.0`. Buat juga
// `let n = Meter::from(7);` dan cetak `n.0`.

// === Soal 012 | Tipe 2 | From & Into | Mudah ===
// Perbaiki error kompilasi berikut agar implementasi `From` lengkap.
//
// struct Nama {
//     isi: String,
// }
// impl From<String> for Nama {}
// let n = Nama::from(String::from("Rina"));
// println!("{}", n.isi);

// === Soal 013 | Tipe 1 | From & Into | Mudah ===
// Buat struct `Titik { x: i32, y: i32 }`. Implementasikan `From<(i32, i32)>`
// untuk Titik. Buat `let t = Titik::from((3, 4));` dan
// `let u: Titik = (5, 6).into();`, lalu cetak koordinat keduanya.

// === Soal 014 | Tipe 2 | From & Into | Mudah ===
// Perbaiki error kompilasi berikut agar nilai `5.into()` jelas tipe tujuannya
// tanpa mengubah implementasi From.
//
// struct Meter(f64);
// impl From<i32> for Meter {
//     fn from(nilai: i32) -> Self {
//         Meter(nilai as f64)
//     }
// }
// let m = 5.into();
// println!("{}", m.0);

// === Soal 015 | Tipe 1 | From & Into | Mudah ===
// Buat struct `Pesan { isi: String }`. Implementasikan `From<&str>` dan
// `From<String>` untuk Pesan. Buat satu instance menggunakan `Pesan::from("halo")`
// dan satu lagi memakai `let p2: Pesan = "dunia".into();`, lalu cetak isi keduanya.

// === Soal 016 | Tipe 2 | From & Into | Mudah ===
// Perbaiki error kompilasi berikut agar angka 5 dapat dikonversi menjadi Meter
// dengan benar.
//
// struct Meter(f64);
// impl From<i32> for Meter {
//     fn from(nilai: i32) -> Self {
//         Meter(nilai as f64)
//     }
// }
// let m: Meter = "5".into();
// println!("{}", m.0);


// ============================================================================
// BAGIAN MUDAH: PANIC! (Soal 017 - 024)
// ============================================================================

// === Soal 017 | Tipe 1 | panic! | Mudah ===
// Buat fungsi `fn cek_umur(umur: u8)` yang memanggil
// `panic!("umur tidak valid: {}", umur)` jika `umur > 150`, selain itu
// mencetak "umur valid: <umur>". Panggil dengan 20, lalu tulis komentar
// singkat bahwa pemanggilan dengan 200 akan menghentikan program.

// === Soal 018 | Tipe 2 | panic! | Mudah ===
// Perbaiki error kompilasi pada pemanggilan `panic!` berikut.
//
// let x = 5;
// panic!("nilai {}", x, 10);

// === Soal 019 | Tipe 1 | panic! | Mudah ===
// Gunakan `assert!(5 > 3);`, `assert_eq!(2 + 2, 4);`, dan
// `assert_ne!(10, 11);`. Setelah ketiganya, cetak "semua asersi lolos".

// === Soal 020 | Tipe 2 | panic! | Mudah ===
// Perbaiki error kompilasi berikut agar asersi memeriksa boolean.
//
// let nilai = 5;
// assert!(nilai);
// println!("ok");

// === Soal 021 | Tipe 1 | panic! | Mudah ===
// Buat `let a = Some(10);` lalu ambil nilainya dengan `.expect("nilai wajib ada")`
// dan cetak. Buat juga `let b = Some(7);` lalu ambil dengan `.unwrap()` dan
// cetak. Tulis komentar singkat perbedaan kegunaan `unwrap` dan `expect`.

// === Soal 022 | Tipe 2 | panic! | Mudah ===
// Perbaiki error kompilasi berikut agar nilai Option dapat diambil dengan
// pesan error yang jelas.
//
// let x = Some(5);
// let y = x.expect();
// println!("{}", y);

// === Soal 023 | Tipe 1 | panic! | Mudah ===
// Buat fungsi `fn bagi(a: i32, b: i32) -> i32` yang memanggil
// `panic!("tidak bisa membagi dengan nol")` jika b == 0, selain itu
// mengembalikan `a / b`. Panggil dengan (10, 2), cetak hasilnya. Jangan
// panggil dengan b = 0.

// === Soal 024 | Tipe 2 | panic! | Mudah ===
// Perbaiki error kompilasi berikut agar asersi dapat dijalankan.
//
// assert_eq(2 + 2, 4);
// println!("benar");


// ============================================================================
// BAGIAN MUDAH: RESULT (Soal 025 - 032)
// ============================================================================

// === Soal 025 | Tipe 1 | Result | Mudah ===
// Buat fungsi `fn bagi(a: i32, b: i32) -> Result<i32, String>` yang
// mengembalikan Ok(a / b) jika b != 0, atau Err(String::from("pembagi nol"))
// jika b == 0. Panggil dengan (10, 2) dan (5, 0), lalu tampilkan hasilnya
// menggunakan match (Ok -> cetak nilai, Err -> cetak pesan).

// === Soal 026 | Tipe 2 | Result | Mudah ===
// Perbaiki error kompilasi berikut agar match menangani kedua kemungkinan
// Result.
//
// fn bagi(a: i32, b: i32) -> Result<i32, String> {
//     if b == 0 {
//         Err(String::from("pembagi nol"))
//     } else {
//         Ok(a / b)
//     }
// }
// match bagi(10, 2) {
//     Ok(v) => println!("{}", v),
// }

// === Soal 027 | Tipe 1 | Result | Mudah ===
// Buat fungsi `fn cek(n: i32) -> Result<i32, String>` yang mengembalikan Ok(n)
// jika n positif, Err("bukan positif") jika tidak. Panggil dengan 5 dan -1.
// Untuk hasil pertama gunakan `.unwrap_or(-1)`, untuk hasil kedua gunakan
// `.is_err()` lalu cetak boolean hasilnya. Cetak juga `.is_ok()` dari hasil
// kedua.

// === Soal 028 | Tipe 2 | Result | Mudah ===
// Perbaiki error kompilasi berikut agar nilai sukses bertipe benar.
//
// fn cek(n: i32) -> Result<i32, String> {
//     if n > 0 {
//         Ok("positif")
//     } else {
//         Err(String::from("bukan positif"))
//     }
// }
// match cek(5) {
//     Ok(v) => println!("{}", v),
//     Err(e) => println!("{}", e),
// }

// === Soal 029 | Tipe 1 | Result | Mudah ===
// Buat enum `Kesalahan { Nol }` dengan `#[derive(Debug)]`. Buat fungsi
// `fn bagi(a: i32, b: i32) -> Result<i32, Kesalahan>` yang mengembalikan
// Err(Kesalahan::Nol) jika b == 0, selain itu Ok(a / b). Panggil dengan (8, 2)
// dan (8, 0), lalu match dan cetak hasil/pesan yang sesuai.

// === Soal 030 | Tipe 2 | Result | Mudah ===
// Perbaiki error kompilasi berikut agar nilai sukses dibungkus dengan benar.
//
// fn dibagi_dua(n: i32) -> Result<i32, String> {
//     if n % 2 == 0 {
//         n / 2
//     } else {
//         Err(String::from("ganjil"))
//     }
// }
// match dibagi_dua(8) {
//     Ok(v) => println!("{}", v),
//     Err(e) => println!("{}", e),
// }

// === Soal 031 | Tipe 1 | Result | Mudah ===
// Buat `let o: Option<i32> = Some(5);` lalu ubah ke Result dengan
// `o.ok_or("tidak ada")` ke variabel `r` bertipe `Result<i32, &str>`, cetak
// hasilnya dengan match. Buat juga `let o2: Option<i32> = None;` dan ubah
// dengan `ok_or("kosong")`, tampilkan Err-nya. Terakhir, buat
// `let r2: Result<i32, &str> = Ok(9);` lalu ubah ke Option dengan `.ok()` dan
// cetak dengan if let.

// === Soal 032 | Tipe 2 | Result | Mudah ===
// Perbaiki error kompilasi berikut agar Result dapat diubah menjadi Option.
//
// let r: Result<i32, String> = Ok(5);
// let o = r.ok_or("gagal");
// println!("{:?}", o);


// ============================================================================
// BAGIAN MENENGAH (Soal 033 - 066)
// ============================================================================

// ============================================================================
// BAGIAN MENENGAH: TYPE COERCION (Soal 033 - 041)
// ============================================================================

// === Soal 033 | Tipe 1 | Type Coercion | Menengah ===
// Buat `let besar: i64 = 5_000_000_000;`. Cast ke i32 dengan `as` dan cetak
// hasilnya (amati pembungkusan/truncation). Buat `let negatif = -5.0_f64;`
// dan `let tinggi = 300.0_f64;`. Cast keduanya ke u8 dengan `as` lalu cetak.
// Jelaskan dalam komentar perilaku saturating pada cast float ke integer.

// === Soal 034 | Tipe 2 | Type Coercion | Menengah ===
// Perbaiki error kompilasi berikut agar String "5" dapat diubah menjadi i32
// dan dicetak sebagai angka.
//
// let teks = String::from("5");
// let angka = teks as i32;
// println!("{}", angka);

// === Soal 035 | Tipe 1 | Type Coercion | Menengah ===
// Buat fungsi `fn info(teks: &str, data: &[i32])` yang mencetak panjang teks
// dan jumlah elemen slice. Buat `String` "Rust" dan `Vec<i32>` berisi
// [1, 2, 3, 4]. Panggil `info` dengan `&teks` dan `&data` tanpa konversi
// manual (deref coercion). Cetak juga `teks.len()` setelahnya.

// === Soal 036 | Tipe 2 | Type Coercion | Menengah ===
// Perbaiki error kompilasi berikut agar penjumlahan dua tipe integer berbeda
// berhasil dan tidak overflow.
//
// let a: i32 = 5;
// let b: i64 = 10;
// let c = a + b;
// println!("{}", c);

// === Soal 037 | Tipe 1 | Type Coercion | Menengah ===
// Buat `let x: u8 = 250;`. Hitung `x + 10` dengan tiga cara:
// `wrapping_add(10)`, `checked_add(10)` (Option), dan `saturating_add(10)`.
// Cetak ketiga hasilnya (untuk `checked_add` gunakan match/if let). Cetak juga
// hasil `x.overflowing_add(10)` menggunakan debug print (`{:?}`).

// === Soal 038 | Tipe 2 | Type Coercion | Menengah ===
// Perbaiki error kompilasi berikut agar karakter 'A' dapat diubah menjadi
// String "A".
//
// let huruf = 'A';
// let s: String = huruf as String;
// println!("{}", s);

// === Soal 039 | Tipe 1 | Type Coercion | Menengah ===
// Buat `let a: i32 = 7;` dan `let b: i32 = 8;`. Hitung rata-rata desimal ke
// variabel `rata: f64` dengan cast yang tepat sehingga pembagian tidak
// terpotong. Cetak hasilnya. Lalu buat `let potong: i32 = (a + b) / 2;` dan
// cetak untuk membandingkan.

// === Soal 040 | Tipe 2 | Type Coercion | Menengah ===
// Perbaiki error kompilasi berikut agar teks "42" dapat menjadi angka i32
// dengan penanganan error yang benar (tanpa `as`).
//
// let teks = "42";
// let n = teks as i32;
// println!("{}", n);

// === Soal 041 | Tipe 1 | Type Coercion | Menengah ===
// Buat `#[repr(u8)] enum Level { Rendah = 1, Sedang = 2, Tinggi = 3 }`.
// Cast `Level::Tinggi as u8` ke variabel `kode` lalu cetak. Buat juga
// `let nilai: u16 = 300; let kecil = nilai as u8;` lalu cetak `kecil`.
// Jelaskan dalam komentar mengapa cast u16 ke u8 bisa berubah nilai.


// ============================================================================
// BAGIAN MENENGAH: FROM & INTO (Soal 042 - 049)
// ============================================================================

// === Soal 042 | Tipe 1 | From & Into | Menengah ===
// Buat struct `Suhu { celsius: f64 }`. Implementasikan `From<i32>` dan
// `From<f64>` untuk Suhu. Buat `let a = Suhu::from(25);`,
// `let b: Suhu = 36.5_f64.into();`, dan `let c: Suhu = 10_i32.into();`.
// Cetak semua nilai celsius-nya.

// === Soal 043 | Tipe 2 | From & Into | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi ke_teks dapat dipanggil dengan
// 123 dan menghasilkan String "123", tanpa mengubah signature fungsi.
//
// fn ke_teks<T: Into<String>>(x: T) -> String {
//     x.into()
// }
// let hasil = ke_teks(123);
// println!("{}", hasil);

// === Soal 044 | Tipe 1 | From & Into | Menengah ===
// Buat struct `Siswa { nama: String, umur: u32 }`. Implementasikan
// `From<(String, u32)>` untuk Siswa. Buat
// `let s: Siswa = (String::from("Ani"), 20).into();` lalu cetak nama dan
// umurnya. Buat juga `let t = Siswa::from((String::from("Budi"), 25));` dan
// cetak field-nya.

// === Soal 045 | Tipe 2 | From & Into | Menengah ===
// Perbaiki error kompilasi berikut agar `into()` memiliki tipe tujuan yang
// jelas dan program dapat mencetak isi Pesan.
//
// struct Pesan {
//     isi: String,
// }
// impl From<&str> for Pesan {
//     fn from(s: &str) -> Self {
//         Pesan { isi: s.to_string() }
//     }
// }
// let p = "halo".into();
// println!("{}", p.isi);

// === Soal 046 | Tipe 1 | From & Into | Menengah ===
// Buat struct `Umur(u8)`. Implementasikan `TryFrom<i32>` untuk Umur dengan
// `type Error = String`; tolak nilai < 0 atau > 150 dengan Err berisi pesan,
// selain itu Ok(Umur(nilai as u8)). Uji `Umur::try_from(20)` dan
// `Umur::try_from(200)`, tampilkan hasilnya dengan match.

// === Soal 047 | Tipe 2 | From & Into | Menengah ===
// Perbaiki error kompilasi berikut agar implementasi TryFrom konsisten dengan
// tipe error yang dideklarasikan.
//
// struct Umur(u8);
// impl TryFrom<i32> for Umur {
//     type Error = String;
//     fn try_from(nilai: i32) -> Result<Self, &'static str> {
//         if nilai >= 0 && nilai <= 150 {
//             Ok(Umur(nilai as u8))
//         } else {
//             Err("di luar rentang")
//         }
//     }
// }
// match Umur::try_from(20) {
//     Ok(u) => println!("{}", u.0),
//     Err(e) => println!("{}", e),
// }

// === Soal 048 | Tipe 1 | From & Into | Menengah ===
// Buat tuple struct `Persen(u8)`. Implementasikan `TryFrom<i32>` untuk Persen
// yang hanya menerima 0..=100, dengan `type Error = String`. Uji konversi
// memakai `let p: Persen = 75_i32.try_into().unwrap();` lalu cetak `p.0`.
// Uji juga `let gagal: Result<Persen, String> = 150_i32.try_into();` dan cetak
// pesan error-nya dengan match.

// === Soal 049 | Tipe 2 | From & Into | Menengah ===
// Perbaiki error kompilasi berikut agar cabang sukses TryFrom mengembalikan
// nilai dengan benar.
//
// struct Persen(u8);
// impl TryFrom<i32> for Persen {
//     type Error = &'static str;
//     fn try_from(nilai: i32) -> Result<Self, Self::Error> {
//         if nilai >= 0 && nilai <= 100 {
//             Persen(nilai as u8)
//         } else {
//             Err("di luar rentang")
//         }
//     }
// }
// match Persen::try_from(50) {
//     Ok(p) => println!("{}", p.0),
//     Err(e) => println!("{}", e),
// }


// ============================================================================
// BAGIAN MENENGAH: PANIC! (Soal 050 - 058)
// ============================================================================

// === Soal 050 | Tipe 1 | panic! | Menengah ===
// Buat fungsi `fn validasi(nilai: i32)` yang memanggil
// `panic!("nilai {} tidak boleh negatif", nilai)` jika nilai < 0, selain itu
// mencetak "valid: <nilai>". Panggil dengan 10. Tambahkan juga satu pemanggilan
// di dalam blok komentar (tidak dieksekusi) yang menunjukkan bagaimana panic
// terjadi untuk nilai -5.

// === Soal 051 | Tipe 2 | panic! | Menengah ===
// Perbaiki error kompilasi berikut agar kedua nilai dapat dibandingkan dengan
// assert_eq.
//
// let a: u8 = 1;
// let b: i32 = 1;
// assert_eq!(a, b);
// println!("sama");

// === Soal 052 | Tipe 1 | panic! | Menengah ===
// Buat fungsi `fn ambil_aman(v: Option<&str>) -> String` yang memakai match:
// Some(s) -> s.to_string(), None -> panic!("data tidak ada"). Panggil dengan
// `Some("halo")`, cetak hasilnya. Tulis juga komentar bahwa memanggil dengan
// `None` akan panic.

// === Soal 053 | Tipe 2 | panic! | Menengah ===
// Perbaiki error kompilasi pada macro asersi berikut agar pesan kustomnya
// berupa teks yang valid.
//
// let a = 2;
// let b = 3;
// assert_eq!(a + b, 5, 123);
// println!("ok");

// === Soal 054 | Tipe 1 | panic! | Menengah ===
// Buat fungsi `fn faktorial(n: u32) -> u32` yang memakai
// `assert!(n <= 20, "n terlalu besar: {}", n);` sebelum loop. Hitung hasil
// dengan loop `for i in 2..=n`. Panggil dengan 5 lalu cetak hasilnya.

// === Soal 055 | Tipe 2 | panic! | Menengah ===
// Perbaiki error kompilasi berikut agar program dapat mencetak nilai 10.
//
// let x = 10;
// let y = x.expect("harus berhasil");
// println!("{}", y);

// === Soal 056 | Tipe 1 | panic! | Menengah ===
// Buat `let data: Option<i32> = None;`. Tulis kode yang menangani `data`
// dengan match agar tidak panic dan mencetak "kosong" untuk None serta "isi:
// <x>" untuk Some. Buat `let isi: Option<i32> = Some(42);` lalu cetak nilainya
// dengan `unwrap_or(0)` dan juga dengan `expect("isi wajib ada")`.

// === Soal 057 | Tipe 2 | panic! | Menengah ===
// Perbaiki error kompilasi berikut agar nilai Option dapat diambil dengan
// benar kemudian dicetak.
//
// let x = Some(5);
// let y = x.unwrap;
// println!("{}", y);

// === Soal 058 | Tipe 1 | panic! | Menengah ===
// Buat array `data = [10, -3, 5, -8, 2]`. Iterasi dengan loop `for x in data`.
// Jika x negatif, panggil `panic!("data negatif ditemukan: {}", x);`. Jika
// tidak, cetak "aman: <x>". Tulis komentar bahwa program akan berhenti pada
// elemen -3 saat dijalankan.


// ============================================================================
// BAGIAN MENENGAH: RESULT (Soal 059 - 066)
// ============================================================================

// === Soal 059 | Tipe 1 | Result | Menengah ===
// Buat fungsi `fn parse_umur(s: &str) -> Result<u8, String>` yang memakai
// `s.parse::<u8>()` dan match: Ok(n) -> Ok(n), Err(_) -> Err(String::from("bukan
// angka")). Uji dengan "25" dan "abc", lalu tampilkan hasilnya dengan match
// (Ok -> cetak angka, Err -> cetak pesan).

// === Soal 060 | Tipe 2 | Result | Menengah ===
// Perbaiki error kompilasi berikut agar operator `?` dapat mempropagasi error
// parse ke String tanpa mengubah tipe return fungsi.
//
// fn parse_plus(s: &str) -> Result<i32, String> {
//     let n: i32 = s.parse()?;
//     Ok(n + 1)
// }
// println!("{:?}", parse_plus("41"));

// === Soal 061 | Tipe 1 | Result | Menengah ===
// Buat fungsi `fn bagi_dua(n: i32) -> Result<i32, String>` yang mengembalikan
// Err("ganjil") jika n ganjil, selain itu Ok(n / 2). Buat fungsi
// `fn hitung(a: i32, b: i32) -> Result<i32, String>` yang memakai operator `?`
// untuk memanggil `bagi_dua(a)?` dan `bagi_dua(b)?`, lalu mengembalikan
// Ok(hasil_a + hasil_b). Uji dengan (4, 8) dan (4, 5), tampilkan hasilnya.

// === Soal 062 | Tipe 2 | Result | Menengah ===
// Perbaiki error kompilasi berikut agar program dapat memproses hasil parse
// tanpa mengubah perilaku yang diinginkan (mencetak 5).
//
// fn main() {
//     let n: i32 = "5".parse()?;
//     println!("{}", n);
// }

// === Soal 063 | Tipe 1 | Result | Menengah ===
// Buat enum `GalatBagi { Nol }` dengan `#[derive(Debug)]`. Buat fungsi
// `fn bagi(a: i32, b: i32) -> Result<i32, GalatBagi>` yang mengembalikan
// Err(GalatBagi::Nol) jika b == 0. Panggil dengan (12, 3) dan (12, 0). Untuk
// keduanya, cetak pesan yang sesuai memakai match.

// === Soal 064 | Tipe 2 | Result | Menengah ===
// Perbaiki error kompilasi berikut agar match mengenali varian Result dengan
// benar.
//
// let hasil: Result<i32, String> = Ok(5);
// match hasil {
//     Ok(v) => println!("sukses {}", v),
//     Error(e) => println!("gagal {}", e),
// }

// === Soal 065 | Tipe 1 | Result | Menengah ===
// Buat fungsi `fn opt_ke_res(o: Option<i32>) -> Result<i32, String>` yang
// mengembalikan `o.ok_or(String::from("kosong"))`. Buat fungsi
// `fn res_ke_opt(r: Result<i32, String>) -> Option<i32>` yang mengembalikan
// `r.ok()`. Uji:
// - opt_ke_res(Some(7)) dan opt_ke_res(None),
// - res_ke_opt(Ok(9)) dan res_ke_opt(Err(String::from("gagal"))).
// Tampilkan semua hasil dengan match.

// === Soal 066 | Tipe 2 | Result | Menengah ===
// Perbaiki error kompilasi berikut agar Option dapat diubah menjadi Result
// dengan pesan error yang sesuai.
//
// let o: Option<i32> = Some(5);
// let r: Result<i32, String> = Ok(o);
// match r {
//     Ok(v) => println!("{}", v),
//     Err(e) => println!("{}", e),
// }


// ============================================================================
// BAGIAN SULIT (Soal 067 - 100)
// ============================================================================

// ============================================================================
// BAGIAN SULIT: TYPE COERCION (Soal 067 - 074)
// ============================================================================

// === Soal 067 | Tipe 1 | Type Coercion | Sulit ===
// Buat `let x: u8 = 200;`. Cetak hasil dari:
// - `x.wrapping_add(100)`
// - `x.checked_add(100)` (tampilkan dengan match/if let)
// - `x.saturating_add(100)`
// - `x.overflowing_add(100)` (print debug)
// Tulis komentar singkat perbedaan perilaku keempatnya.

// === Soal 068 | Tipe 2 | Type Coercion | Sulit ===
// Program ingin menghitung pembagian desimal 10 / 3, tetapi cast membuat
// ekspresi bertipe salah. Perbaiki agar hasilnya bertipe f64 dan mencetak
// nilai pembagian desimal yang benar.
//
// let a = 10_i32;
// let b = 3_i32;
// let hasil = a / b as f64;
// println!("{}", hasil);

// === Soal 069 | Tipe 1 | Type Coercion | Sulit ===
// Buat `let f = -3.9_f64;`. Cast ke i32, u32, dan i8 dengan `as`, cetak ketiga
// hasilnya. Buat juga `let g = 300.7_f64;` lalu cast ke u8 dan i8, cetak
// hasilnya. Jelaskan dalam komentar mengapa cast ke unsigned dari nilai negatif
// menghasilkan 0, bukan membungkus.

// === Soal 070 | Tipe 2 | Type Coercion | Sulit ===
// Perbaiki error kompilasi berikut agar kode perintah dapat diperoleh dari
// enum dengan benar.
//
// enum Perintah {
//     Tambah(i32),
//     Kurang(i32),
// }
// let p = Perintah::Tambah(5);
// let kode = p as u8;
// println!("{}", kode);

// === Soal 071 | Tipe 1 | Type Coercion | Sulit ===
// Buat struct `Kotak { nilai: i32 }`. Implementasikan `std::ops::Deref` untuk
// Kotak dengan `type Target = i32;` dan `fn deref(&self) -> &i32` yang
// mengembalikan `&self.nilai`. Buat fungsi `fn tambah_satu(n: &i32) -> i32`
// yang mengembalikan `n + 1`. Buat instance Kotak { nilai: 41 }, panggil
// `tambah_satu(&kotak)` tanpa `.nilai`, lalu cetak hasilnya.

// === Soal 072 | Tipe 2 | Type Coercion | Sulit ===
// Perbaiki error kompilasi berikut agar String dapat digunakan sebagai `&str`
// melalui borrow, tanpa memindahkan isi String.
//
// let s = String::from("halo");
// let p: &str = s;
// println!("{}", p);

// === Soal 073 | Tipe 1 | Type Coercion | Sulit ===
// Buat fungsi `fn ke_u8(nilai: i64) -> Result<u8, String>` yang memakai
// `u8::try_from(nilai)` dan match: Ok(v) -> Ok(v), Err(_) -> Err(String::from(
// "di luar jangkauan u8")). Uji dengan 200, 300, dan -1, lalu cetak hasilnya
// dengan match.

// === Soal 074 | Tipe 2 | Type Coercion | Sulit ===
// Perbaiki error kompilasi berikut agar hasil penambahan 255 + 1 ke dalam u8
// dapat dikompilasi dan mencetak nilai pembungkusan yang benar.
//
// let x: u8 = 255 + 1;
// println!("{}", x);


// ============================================================================
// BAGIAN SULIT: FROM & INTO (Soal 075 - 083)
// ============================================================================

// === Soal 075 | Tipe 1 | From & Into | Sulit ===
// Buat struct `Kota { nama: String }`. Implementasikan `From<&str>` dan
// `From<String>` untuk Kota. Buat array `kata = ["Bandung", "Surabaya", "Medan"]`.
// Iterasi array, masukkan setiap hasil konversi `.into()` ke `Vec<Kota>`.
// Cetak semua nama kota dari vector tersebut.

// === Soal 076 | Tipe 2 | From & Into | Sulit ===
// Perbaiki error kompilasi berikut agar pemanggilan `proses(5.0)` berhasil
// dan menghasilkan Meter dengan nilai 5.0, tanpa menghapus implementasi yang
// sudah ada.
//
// struct Meter(f64);
// impl From<i32> for Meter {
//     fn from(nilai: i32) -> Self {
//         Meter(nilai as f64)
//     }
// }
// fn proses<T: Into<Meter>>(x: T) -> Meter {
//     x.into()
// }
// let m = proses(5.0);
// println!("{}", m.0);

// === Soal 077 | Tipe 1 | From & Into | Sulit ===
// Buat enum `GalatEmail { TanpaAt, TerlaluPendek }` dengan `#[derive(Debug)]`.
// Buat struct `Email(String)`. Implementasikan `TryFrom<&str>` untuk Email
// dengan `type Error = GalatEmail`: kembalikan Err(TerlaluPendek) jika panjang
// < 5, Err(TanpaAt) jika tidak mengandung '@', selain itu Ok(Email(teks.to_string())).
// Uji "a@b.c", "abc", dan "abcdef", cetak hasilnya dengan match.

// === Soal 078 | Tipe 2 | From & Into | Sulit ===
// Perbaiki error kompilasi berikut agar TryFrom mengembalikan error String
// yang rapi untuk nilai di luar 0..=255.
//
// struct Kecil(u8);
// impl TryFrom<i32> for Kecil {
//     type Error = String;
//     fn try_from(n: i32) -> Result<Self, Self::Error> {
//         let nilai = u8::try_from(n)?;
//         Ok(Kecil(nilai))
//     }
// }
// match Kecil::try_from(300) {
//     Ok(k) => println!("{}", k.0),
//     Err(e) => println!("{}", e),
// }

// === Soal 079 | Tipe 1 | From & Into | Sulit ===
// Buat struct `Barang { nama: String, harga: u32 }` dan struct
// `Ringkasan { teks: String }`. Implementasikan `From<Barang>` untuk Ringkasan
// yang menghasilkan teks "<nama> - Rp<harga>". Buat dua Barang, ubah keduanya
// menjadi Ringkasan memakai `.into()` dan simpan di `Vec<Ringkasan>`, lalu
// cetak semua teks ringkasannya.

// === Soal 080 | Tipe 2 | From & Into | Sulit ===
// Perbaiki error kompilasi berikut agar implementasi From untuk struct generik
// berlaku untuk semua tipe T.
//
// struct Bungkus<T>(T);
// impl From<T> for Bungkus<T> {
//     fn from(v: T) -> Self {
//         Bungkus(v)
//     }
// }
// let b: Bungkus<i32> = 5.into();
// println!("{}", b.0);

// === Soal 081 | Tipe 1 | From & Into | Sulit ===
// Buat struct `Celsius(f64)` dan `Fahrenheit(f64)`. Implementasikan
// `From<Celsius> for Fahrenheit` (rumus F = C * 9.0 / 5.0 + 32.0) dan
// `From<Fahrenheit> for Celsius` (rumus C = (F - 32.0) * 5.0 / 9.0). Buat
// `Celsius(100.0)`, konversi ke Fahrenheit memakai `.into()`, lalu konversi
// kembali ke Celsius memakai `.into()`. Cetak ketiga nilai.

// === Soal 082 | Tipe 2 | From & Into | Sulit ===
// Perbaiki error kompilasi berikut agar konversi literal 5 menjadi Meter
// memiliki tipe sumber yang jelas.
//
// struct Meter(f64);
// impl From<i32> for Meter {
//     fn from(v: i32) -> Self { Meter(v as f64) }
// }
// impl From<u32> for Meter {
//     fn from(v: u32) -> Self { Meter(v as f64) }
// }
// let m = 5.into();
// println!("{}", m.0);

// === Soal 083 | Tipe 2 | From & Into | Sulit ===
// Perbaiki error kompilasi berikut agar TryFrom mengembalikan Err ketika nilai
// di luar rentang 0..=150.
//
// struct Umur(u8);
// impl TryFrom<i32> for Umur {
//     type Error = &'static str;
//     fn try_from(nilai: i32) -> Result<Self, Self::Error> {
//         if nilai >= 0 && nilai <= 150 {
//             Ok(Umur(nilai as u8))
//         }
//         Err("tidak valid")
//     }
// }
// println!("ok");


// ============================================================================
// BAGIAN SULIT: PANIC! (Soal 084 - 091)
// ============================================================================

// === Soal 084 | Tipe 1 | panic! | Sulit ===
// Buat fungsi `fn kategori(n: u32) -> &'static str` yang memakai match:
// 0 -> "nol", 1 -> "satu", selain itu memanggil
// `unreachable!("hanya 0 atau 1")`. Panggil dengan 0 dan 1, cetak hasilnya.
// Tulis komentar bahwa `unreachable!` menandai cabang yang seharusnya tidak
// pernah tercapai.

// === Soal 085 | Tipe 2 | panic! | Sulit ===
// Perbaiki error kompilasi berikut agar asersi memeriksa kondisi yang bernilai
// benar untuk nilai 5.
//
// let nilai = 5;
// assert!(nilai);
// println!("nilai positif");

// === Soal 086 | Tipe 1 | panic! | Sulit ===
// Buat fungsi `fn cek_indeks(data: &[i32], idx: usize)` yang memakai
// `assert!(idx < data.len(), "indeks {} di luar panjang {}", idx, data.len());`
// sebelum mengakses `data[idx]`, lalu cetak elemennya. Panggil dengan
// `&[10, 20, 30]` dan indeks 1. Tulis juga komentar bahwa indeks 5 akan memicu
// panic dengan pesan kustom.

// === Soal 087 | Tipe 2 | panic! | Sulit ===
// Perbaiki error kompilasi berikut agar pesan kustom `expect` berupa string.
//
// let x = Some(8);
// let y = x.expect(123);
// println!("{}", y);

// === Soal 088 | Tipe 1 | panic! | Sulit ===
// Buat fungsi `fn cek_semua()` yang menggunakan `assert!`, `assert_eq!`, dan
// `assert_ne!` untuk memeriksa minimal empat kondisi berbeda (misalnya
// perbandingan angka, String, dan panjang slice). Setelah semua asersi, cetak
// "semua pemeriksaan lolos". Panggil fungsi tersebut dari kode uji.

// === Soal 089 | Tipe 2 | panic! | Sulit ===
// Kode berikut panic saat dijalankan karena `unwrap()` pada hasil get yang
// None. Perbaiki agar program tidak panic dan mencetak 0 bila indeks tidak ada.
//
// let v = vec![1, 2, 3];
// let x = v.get(5).unwrap();
// println!("{}", x);

// === Soal 090 | Tipe 1 | panic! | Sulit ===
// Buat struct `Suhu { celsius: f64 }`. Buat fungsi
// `fn buat_suhu(c: f64) -> Suhu` yang memakai
// `assert!(c >= -273.15, "suhu di bawah nol mutlak: {}", c);` lalu
// mengembalikan Suhu { celsius: c }. Panggil dengan 25.0, cetak celsius-nya.
// Tulis komentar bahwa pemanggilan dengan -300.0 akan panic.

// === Soal 091 | Tipe 2 | panic! | Sulit ===
// Perbaiki error kompilasi berikut agar error dapat ditangani dengan match
// dan program mencetak "gagal" tanpa panic.
//
// enum Galat {
//     Rusak,
// }
// fn coba() -> Result<i32, Galat> {
//     Err(Galat::Rusak)
// }
// let n = coba().unwrap();
// println!("{}", n);


// ============================================================================
// BAGIAN SULIT: RESULT (Soal 092 - 100)
// ============================================================================

// === Soal 092 | Tipe 1 | Result | Sulit ===
// Buat enum `GalatMatematika { BagiNol, Negatif }` dengan `#[derive(Debug)]`.
// Buat fungsi `fn operasi(a: i32, b: i32) -> Result<i32, GalatMatematika>`:
// jika b == 0 kembalikan Err(BagiNol); jika a < 0 kembalikan Err(Negatif);
// selain itu Ok(a / b). Uji (10, 2), (10, 0), dan (-5, 2). Tampilkan hasil ketiga
// pemanggilan dengan match yang juga membedakan varian error-nya.

// === Soal 093 | Tipe 2 | Result | Sulit ===
// Perbaiki error kompilasi berikut agar error parse dapat dipropagasi ke tipe
// error kustom `Galat`.
//
// #[derive(Debug)]
// enum Galat {
//     Angka,
// }
// fn parse(s: &str) -> Result<i32, Galat> {
//     let n: i32 = s.parse()?;
//     Ok(n)
// }
// println!("{:?}", parse("42"));

// === Soal 094 | Tipe 1 | Result | Sulit ===
// Buat enum `Galat { Format }` dengan `#[derive(Debug)]`. Implementasikan
// `From<std::num::ParseIntError>` untuk Galat yang selalu mengembalikan
// Galat::Format. Buat fungsi `fn jumlah_parse(a: &str, b: &str) -> Result<i32, Galat>`
// yang memakai `a.parse::<i32>()?` dan `b.parse::<i32>()?` lalu mengembalikan
// Ok(hasil_a + hasil_b). Uji dengan ("10", "20") dan ("10", "x"), tampilkan
// hasilnya dengan match.

// === Soal 095 | Tipe 2 | Result | Sulit ===
// Perbaiki error kompilasi berikut agar `?` dapat digunakan pada Option di
// dalam fungsi yang mengembalikan Result, tanpa mengubah perilaku fungsi.
//
// fn ambil(v: &[i32], i: usize) -> Option<i32> {
//     let nilai = *v.get(i)?;
//     if nilai > 0 { Some(nilai) } else { None }
// }
// fn proses(v: &[i32]) -> Result<i32, String> {
//     let hasil = ambil(v, 0)?;
//     Ok(hasil)
// }
// println!("{:?}", proses(&[5, 6]));

// === Soal 096 | Tipe 1 | Result | Sulit ===
// Buat enum `Galat { Kosong, Format }` dengan `#[derive(Debug)]` dan
// implementasikan `From<std::num::ParseIntError>` untuk Galat (menghasilkan
// Galat::Format). Buat fungsi
// `fn jumlah_semua(daftar: &[&str]) -> Result<i32, Galat>`: jika daftar kosong
// kembalikan Err(Galat::Kosong); jika tidak, jumlahkan semua hasil parse
// memakai loop dan `?` (parse dengan tipe i32). Uji dengan `["1", "2", "3"]`,
// `["4", "x"]`, dan `&[]`. Tampilkan hasilnya dengan match.

// === Soal 097 | Tipe 2 | Result | Sulit ===
// Perbaiki error kompilasi berikut agar error dari `parse` dapat dipropagasi
// ke `utama` tanpa mengubah signature fungsi `parse`.
//
// #[derive(Debug)]
// enum Galat {
//     Format,
// }
// fn parse(s: &str) -> Result<i32, Galat> {
//     if s == "ok" { Ok(1) } else { Err(Galat::Format) }
// }
// fn utama(s: &str) -> Result<i32, String> {
//     let n = parse(s)?;
//     Ok(n + 1)
// }
// println!("{:?}", utama("ok"));

// === Soal 098 | Tipe 1 | Result | Sulit ===
// Buat enum `GalatUmur { BukanAngka, TerlaluTua }` dengan `#[derive(Debug)]`.
// Implementasikan `From<std::num::ParseIntError>` untuk GalatUmur yang
// menghasilkan BukanAngka. Buat fungsi
// `fn ubah_umur(s: &str) -> Result<u8, GalatUmur>` yang mem-parse `s` menjadi
// u32 memakai `?`, lalu jika hasil > 150 kembalikan Err(TerlaluTua), selain
// itu Ok(nilai as u8). Uji dengan "25", "abc", dan "200", tampilkan hasilnya
// dengan match yang membedakan kedua varian error.

// === Soal 099 | Tipe 2 | Result | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi bagi mengembalikan error String
// yang konsisten.
//
// fn bagi(a: i32, b: i32) -> Result<i32, String> {
//     if b == 0 {
//         Err("nol")
//     } else {
//         Ok(a / b)
//     }
// }
// match bagi(10, 0) {
//     Ok(v) => println!("{}", v),
//     Err(e) => println!("{}", e),
// }

// === Soal 100 | Tipe 2 | Result | Sulit ===
// Perbaiki error kompilasi berikut agar match menangani semua varian error
// yang mungkin dikembalikan `proses`.
//
// #[derive(Debug)]
// enum Galat {
//     A,
//     B,
// }
// fn proses(n: i32) -> Result<i32, Galat> {
//     if n > 0 {
//         Ok(n)
//     } else if n < 0 {
//         Err(Galat::A)
//     } else {
//         Err(Galat::B)
//     }
// }
// let r = proses(0);
// match r {
//     Ok(n) => println!("{}", n),
//     Err(Galat::A) => println!("A"),
// }

fn main() {}
