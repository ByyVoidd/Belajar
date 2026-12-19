// ============================================================================
// LATIHAN RUST 100 SOAL: KOLEKSI STANDAR (STRING, VECTORS, HASHMAPS)
// Format header: // === Soal NNN | Tipe X | Topik | Kesulitan ===
// Tipe 1 = tulis kode sesuai instruksi.
// Tipe 2 = potongan kode error, temukan dan perbaiki error-nya.
// Semua soal berada di dalam komentar; fn main() tetap kosong di bawah.
// Tidak ada kunci jawaban di file ini.
// ============================================================================


// ============================================================================
// BAGIAN MUDAH (Soal 001 - 032)
// ============================================================================

// === Soal 001 | Tipe 1 | String | Mudah ===
// Buat String `teks` dari "Rust" menggunakan String::from. Tambahkan " itu "
// dengan push_str, lalu tambahkan karakter '!' dengan push. Cetak isi `teks`
// dan panjangnya menggunakan `.len()`.

// === Soal 002 | Tipe 2 | String | Mudah ===
// Perbaiki error kompilasi berikut agar String dapat ditambah isinya.
//
// let s = String::from("Halo");
// s.push_str(" dunia");
// println!("{}", s);

// === Soal 003 | Tipe 1 | String | Mudah ===
// Buat dua String: `a` dari String::from("Rust") dan `b` dari "Rust".to_string().
// Bandingkan keduanya dengan `==`, cetak hasil perbandingan, lalu cetak `a`
// dan `b`.

// === Soal 004 | Tipe 2 | String | Mudah ===
// Perbaiki error kompilasi berikut agar program mengambil karakter pertama
// dari String tanpa mengubah isi string.
//
// let s = String::from("Rust");
// let c = s[0];
// println!("{}", c);

// === Soal 005 | Tipe 1 | String | Mudah ===
// Buat String dari "Pemrograman". Ambil slice
// `&teks[0..3]` dan cetak. Lalu ambil `teks.get(3..6)` dan cetak hasilnya
// menggunakan if let Some.

// === Soal 006 | Tipe 2 | String | Mudah ===
// Kode ini panic saat dijalankan karena batas slicing bukan batas karakter
// UTF-8 yang valid. Perbaiki agar program dapat memotong bagian awal string
// dengan aman dan mencetak string kosong bila batas tidak valid.
//
// let s = String::from("éclair");
// let potong = &s[0..1];
// println!("{}", potong);

// === Soal 007 | Tipe 1 | String | Mudah ===
// Buat fungsi `fn sapa(nama: &str) -> String` yang mengembalikan
// format "Halo, <nama>!". Buat String `nama = String::from("Budi")`, panggil
// `sapa(&nama)`, lalu cetak hasilnya. Cetak juga `nama` untuk memastikan
// String asli masih bisa dipakai.

// === Soal 008 | Tipe 2 | String | Mudah ===
// Perbaiki error kompilasi berikut agar `teks` tetap bisa dipakai setelah
// fungsi `hitung` dipanggil, tanpa mengubah signature fungsi `hitung`.
//
// fn hitung(s: String) -> usize {
//     s.len()
// }
// let teks = String::from("abc");
// let jumlah = hitung(teks);
// println!("{} {}", jumlah, teks.len());

// === Soal 009 | Tipe 1 | String | Mudah ===
// Buat String "Rust!". Iterasi karakter-karakter dengan `for c in teks.chars()`
// dan cetak setiap karakter dengan format "char: <c>". Hitung juga jumlah
// byte dengan `teks.bytes().count()` lalu cetak hasilnya.

// === Soal 010 | Tipe 2 | String | Mudah ===
// Perbaiki error kompilasi berikut agar karakter dari String dapat diiterasi.
//
// let s = String::from("abc");
// for c in s.chars {
//     println!("{}", c);
// }

// === Soal 011 | Tipe 1 | String | Mudah ===
// Buat String kosong dengan kapasitas awal 10: String::with_capacity(10).
// Tambahkan "halo" dengan push_str, lalu cetak isi, `.len()`, dan `.capacity()`.
// Buat variabel bool `cukup` yang bernilai `kapasitas >= 10` dan cetak nilainya.


// ============================================================================
// BAGIAN MUDAH: VECTORS (Soal 012 - 022)
// ============================================================================

// === Soal 012 | Tipe 1 | Vectors | Mudah ===
// Buat `Vec<i32>` kosong dengan Vec::new(). Push 1, 2, dan 3. Cetak isi vector
// dengan `{:?}` dan panjangnya. Pop satu elemen, simpan hasilnya, lalu cetak
// elemen yang di-pop (gunakan match atau if let) serta isi vector sekarang.

// === Soal 013 | Tipe 2 | Vectors | Mudah ===
// Perbaiki error kompilasi berikut agar vektor kosong memiliki tipe elemen
// yang jelas dan program dapat berjalan.
//
// let v = Vec::new();
// println!("{}", v.len());

// === Soal 014 | Tipe 1 | Vectors | Mudah ===
// Buat vector `[1, 2, 3, 4, 5]` dengan macro vec!. Hitung total semua elemen
// memakai loop `for x in &data`, lalu cetak total dan isi vector aslinya.

// === Soal 015 | Tipe 2 | Vectors | Mudah ===
// Kode berikut panic saat dijalankan karena indeks di luar batas. Perbaiki
// agar program tidak panic dan mencetak "tidak ada" jika indeks 3 tidak ada.
//
// let v = vec![1, 2, 3];
// println!("{}", v[3]);

// === Soal 016 | Tipe 1 | Vectors | Mudah ===
// Buat fungsi `fn ambil(v: &Vec<i32>, indeks: usize) -> Option<i32>` yang
// memakai `v.get(indeks)` dan mengembalikan Some(nilai) jika ada atau None.
// Uji dengan vector `[10, 20, 30]` pada indeks 1 dan 5, lalu cetak hasilnya
// dengan if let.

// === Soal 017 | Tipe 2 | Vectors | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah logika yang diinginkan,
// yaitu mencetak elemen pertama lalu menambahkan 4 ke vector.
//
// let mut v = vec![1, 2, 3];
// let pertama = &v[0];
// v.push(4);
// println!("{}", pertama);

// === Soal 018 | Tipe 1 | Vectors | Mudah ===
// Buat vector `[3, 6, 9]`. Iterasi dengan `for x in &data` dan cetak tiap
// elemen. Lalu iterasi dengan `for x in &mut data` dan kalikan setiap elemen
// dengan 2 (gunakan `*x`). Setelah itu cetak isi vector akhirnya.

// === Soal 019 | Tipe 2 | Vectors | Mudah ===
// Perbaiki error kompilasi berikut agar vector `v` masih dapat dipakai setelah
// loop pertama.
//
// let v = vec![String::from("a"), String::from("b")];
// for s in v {
//     println!("{}", s);
// }
// println!("{:?}", v);

// === Soal 020 | Tipe 1 | Vectors | Mudah ===
// Buat enum `Tugas { Selesai(String), Belum(String) }`. Buat vector berisi
// tiga varian (dua Selesai, satu Belum). Iterasi dengan `for t in &daftar`
// dan match: untuk Selesai cetak "selesai: <nama>", untuk Belum cetak
// "belum: <nama>".

// === Soal 021 | Tipe 2 | Vectors | Mudah ===
// Perbaiki error kompilasi berikut agar vector dapat menyimpan varian enum
// dengan tipe data yang benar.
//
// enum Item {
//     Buku(String),
//     Angka(i32),
// }
// let daftar = vec![
//     Item::Buku(String::from("Rust")),
//     Item::Angka(String::from("lima")),
// ];
// for item in &daftar {
//     match item {
//         Item::Buku(j) => println!("buku: {}", j),
//         Item::Angka(n) => println!("angka: {}", n),
//     }
// }

// === Soal 022 | Tipe 1 | Vectors | Mudah ===
// Buat vector berisi lima angka 0 dengan `vec![0; 5]`. Ubah elemen indeks 2
// menjadi 9. Cetak isi vector, panjangnya, lalu lakukan `remove(0)` dan cetak
// isi vector setelahnya.


// ============================================================================
// BAGIAN MUDAH: HASHMAPS (Soal 023 - 032)
// ============================================================================

// === Soal 023 | Tipe 1 | HashMaps | Mudah ===
// Buat `HashMap<String, u32>` kosong. Insert "apel" -> 10 dan "jeruk" -> 5.
// Ambil stok "apel" dengan `get("apel")`, cetak hasilnya memakai if let Some.
// Cetak juga jumlah entri dengan `.len()`.

// === Soal 024 | Tipe 2 | HashMaps | Mudah ===
// Perbaiki error kompilasi berikut agar program dapat memakai HashMap.
//
// let mut map = HashMap::new();
// map.insert(String::from("a"), 1);
// println!("{:?}", map);

// === Soal 025 | Tipe 1 | HashMaps | Mudah ===
// Buat HashMap `nilai` berisi "Ani" -> 80, "Budi" -> 90, "Citra" -> 75.
// Cetak nilai "Ani" memakai if let Some. Untuk "Dedi" yang tidak ada, cetak
// "tidak ada data" jika `get` menghasilkan None.

// === Soal 026 | Tipe 2 | HashMaps | Mudah ===
// Perbaiki error kompilasi berikut agar nilai dari map dapat ditambah 5
// sebelum dicetak.
//
// let mut map = HashMap::new();
// map.insert("a", 10);
// let v = map.get("a");
// println!("{}", v + 5);

// === Soal 027 | Tipe 1 | HashMaps | Mudah ===
// Buat array `kata = ["apel", "jeruk", "apel", "mangga", "apel"]`. Buat
// HashMap<&str, u32> kosong, lalu iterasi array dan hitung kemunculan setiap
// kata memakai `entry(k).or_insert(0)` dan tambah 1. Cetak isi map.

// === Soal 028 | Tipe 2 | HashMaps | Mudah ===
// Perbaiki error kompilasi berikut agar HashMap bertipe jelas dan insert
// berhasil.
//
// let mut stok: HashMap<String, i32> = HashMap::new();
// stok.insert("apel", 10);
// println!("{:?}", stok);

// === Soal 029 | Tipe 1 | HashMaps | Mudah ===
// Buat String `kunci = String::from("kunci")` dan String
// `nilai = String::from("nilai")`. Insert keduanya ke HashMap<String, String>.
// Lalu iterasi map dengan `for (k, v) in &map` dan cetak pasangan kunci-nilainya.

// === Soal 030 | Tipe 2 | HashMaps | Mudah ===
// Perbaiki error kompilasi berikut agar data yang sudah dimasukkan ke map
// tidak hilang dan kunci/nilai tetap dapat dicetak setelahnya.
//
// let k = String::from("k");
// let v = String::from("v");
// let mut map = HashMap::new();
// map.insert(k, v);
// println!("{} {}", k, v);

// === Soal 031 | Tipe 1 | HashMaps | Mudah ===
// Buat HashMap `harga` berisi "apel" -> 10 lalu perbarui menjadi 15 dengan
// dua cara: (1) insert ulang, (2) ambil referensi mutable memakai `get_mut`
// jika ada, lalu tambah 5. Cetak isi map setiap kali setelah perubahan.

// === Soal 032 | Tipe 2 | HashMaps | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan operasi pada map.
//
// let mut map = HashMap::new();
// map.insert("a", 1);
// let v = map.get("a").unwrap();
// map.insert("b", 2);
// println!("{}", v);


// ============================================================================
// BAGIAN MENENGAH (Soal 033 - 066)
// ============================================================================

// === Soal 033 | Tipe 1 | String | Menengah ===
// Buat String "Pemrograman Rust". Hitung jumlah huruf vokal dan konsonan
// dengan iterasi `for c in teks.chars()` dan match karakter huruf kecil:
// vokal a/i/u/e/o dihitung vokal, alfabet lain dihitung konsonan, spasi
// diabaikan. Cetak kedua jumlah.

// === Soal 034 | Tipe 2 | String | Menengah ===
// Perbaiki error kompilasi berikut agar String bertambah teks yang benar.
//
// let mut s = String::from("Halo");
// s.push(" dunia");
// println!("{}", s);

// === Soal 035 | Tipe 1 | String | Menengah ===
// Buat fungsi `fn potong_aman(s: &str, maks: usize) -> &str` yang memotong
// string paling banyak `maks` byte tetapi tidak melewati batas karakter UTF-8:
// mulai dari `maks.min(s.len())`, turunkan indeks selama
// `!s.is_char_boundary(indeks)`, lalu kembalikan `&s[..indeks]`. Uji dengan
// `"éclair"` dan maks 1, serta `"Rust"` dan maks 2. Cetak hasil dan panjangnya.

// === Soal 036 | Tipe 2 | String | Menengah ===
// Perbaiki error kompilasi berikut agar hasil berisi "haha".
//
// let s = "ha" + "ha";
// println!("{}", s);

// === Soal 037 | Tipe 1 | String | Menengah ===
// Buat fungsi `fn ke_string(s: &str) -> String` yang mengembalikan
// `s.to_string()`, dan `fn ke_str(s: &String) -> &str` yang mengembalikan
// `s.as_str()`. Uji: buat &str "Rust", konversi ke String, cetak; lalu ambil
// &str dari String tersebut dan cetak juga panjangnya.

// === Soal 038 | Tipe 2 | String | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi mengembalikan teks yang sama
// tanpa mengembalikan referensi ke data lokal.
//
// fn ke_str(s: &str) -> &str {
//     let milik = String::from(s);
//     milik.as_str()
// }
// let hasil = ke_str("halo");
// println!("{}", hasil);

// === Soal 039 | Tipe 1 | String | Menengah ===
// Buat String "RuSt 2026!". Hitung jumlah huruf besar (is_ascii_uppercase),
// huruf kecil (is_ascii_lowercase), digit (is_ascii_digit), dan karakter lain
// dengan iterasi chars. Cetak masing-masing jumlah dalam satu baris.

// === Soal 040 | Tipe 2 | String | Menengah ===
// Perbaiki error kompilasi berikut agar karakter dari String dapat ditambahkan
// ke String yang sama.
//
// let mut s = String::from("abc");
// for c in s.chars() {
//     s.push(c);
// }
// println!("{}", s);

// === Soal 041 | Tipe 1 | String | Menengah ===
// Buat String dengan `String::with_capacity(20)`. Tambahkan "Rust", lalu " ",
// lalu "Collections". Cetak isi, `.len()`, dan `.capacity()`. Cetak juga hasil
// perbandingan `len <= capacity`.

// === Soal 042 | Tipe 2 | String | Menengah ===
// Perbaiki error kompilasi berikut agar referensi bytes dan modifikasi String
// tidak saling bertabrakan.
//
// let mut s = String::from("abc");
// let bytes = s.as_bytes();
// s.push('d');
// println!("{:?}", bytes);

// === Soal 043 | Tipe 1 | String | Menengah ===
// Buat array `kata = ["satu", "dua", "tiga", "empat"]`. Buat String kosong
// `gabung`. Iterasi array; untuk setiap kata, jika bukan kata pertama tambahkan
// "-" dulu, lalu tambahkan katanya. Cetak hasil akhirnya.

// === Soal 044 | Tipe 2 | String | Menengah ===
// Kode berikut panic saat dijalankan karena batas slicing berada di tengah
// karakter multi-byte. Perbaiki agar program tidak panic dan mencetak string
// kosong jika indeks tidak valid.
//
// let s = String::from("日本語");
// let potong = &s[0..2];
// println!("{}", potong);


// ============================================================================
// BAGIAN MENENGAH: VECTORS (Soal 045 - 055)
// ============================================================================

// === Soal 045 | Tipe 2 | Vectors | Menengah ===
// Perbaiki error kompilasi berikut agar vector tetap memiliki satu tipe elemen
// yang konsisten.
//
// let mut v = vec![1, 2, 3];
// v.push(4.5);
// println!("{:?}", v);

// === Soal 046 | Tipe 1 | Vectors | Menengah ===
// Buat vector `["a", "b", "c", "d"]` bertipe Vec<&str>. Sisipkan "x" di indeks
// 1 dengan `insert`, lalu hapus elemen indeks 3 dengan `remove` dan simpan
// hasilnya. Cetak elemen yang dihapus dan isi vector akhir.

// === Soal 047 | Tipe 2 | Vectors | Menengah ===
// Perbaiki error kompilasi berikut agar kedua elemen dapat diubah tanpa
// mengubah isi atau urutan vector.
//
// let mut v = vec![1, 2, 3];
// let a = &mut v[0];
// let b = &mut v[1];
// *a += 1;
// *b += 2;
// println!("{:?}", v);

// === Soal 048 | Tipe 1 | Vectors | Menengah ===
// Buat vector nama bertipe Vec<String> berisi "Ani", "Budi", "Citra". Buat
// fungsi `fn total_huruf(daftar: &[String]) -> usize` yang menjumlahkan panjang
// setiap nama memakai loop. Panggil fungsi tersebut dengan `&nama` (tanpa
// memindahkan ownership vector), lalu cetak total dan isi vector nama.

// === Soal 049 | Tipe 2 | Vectors | Menengah ===
// Perbaiki error kompilasi berikut agar elemen dapat diubah/ditambah tanpa
// konflik peminjaman.
//
// let mut v = vec![1, 2, 3];
// for x in &mut v {
//     if *x == 2 {
//         v.push(4);
//     }
// }
// println!("{:?}", v);

// === Soal 050 | Tipe 1 | Vectors | Menengah ===
// Buat enum `Bentuk { Lingkaran(f64), Persegi(f64) }`. Buat vector berisi
// Lingkaran(7.0), Persegi(4.0), dan Lingkaran(3.0). Iterasi vector dan hitung
// total luas dengan match (lingkaran 3.14 * r * r, persegi s * s). Cetak total
// luas setelah loop.

// === Soal 051 | Tipe 2 | Vectors | Menengah ===
// Perbaiki error kompilasi berikut agar vector angka dapat diisi nilai yang
// sesuai tipenya.
//
// let mut v = vec![0; 3];
// v[0] = "nol";
// println!("{:?}", v);

// === Soal 052 | Tipe 1 | Vectors | Menengah ===
// Buat fungsi `fn ambil(v: &[i32], indeks: usize) -> Option<i32>` yang memakai
// `match v.get(indeks)`: Some(&x) -> Some(x), None -> None. Uji dengan vector
// `[5, 10, 15]` untuk indeks 0, 2, dan 9. Tampilkan masing-masing hasil memakai
// if let / match.

// === Soal 053 | Tipe 2 | Vectors | Menengah ===
// Kode berikut panic saat dijalankan karena memanggil `unwrap()` pada hasil
// pop dari vector kosong. Perbaiki agar program mencetak "kosong" dan tidak
// panic.
//
// let mut v: Vec<i32> = vec![];
// let x = v.pop().unwrap();
// println!("{}", x);

// === Soal 054 | Tipe 1 | Vectors | Menengah ===
// Buat vector tuple `(String, u32)` berisi ("Ani", 20), ("Budi", 25),
// ("Citra", 22). Cari elemen dengan umur terbesar menggunakan loop, simpan
// nama dan umurnya, lalu cetak. Setelah itu ubah umur semua anggota dengan
// iterasi `&mut` (tambah 1) dan cetak isi vector akhirnya.

// === Soal 055 | Tipe 2 | Vectors | Menengah ===
// Perbaiki error kompilasi berikut agar semua elemen genap dapat dihapus dari
// vector tanpa konflik peminjaman.
//
// let mut v = vec![1, 2, 3, 4, 5, 6];
// for x in &v {
//     if *x % 2 == 0 {
//         v.remove(0);
//     }
// }
// println!("{:?}", v);


// ============================================================================
// BAGIAN MENENGAH: HASHMAPS (Soal 056 - 066)
// ============================================================================

// === Soal 056 | Tipe 1 | HashMaps | Menengah ===
// Buat HashMap<String, u32> `stok` berisi "apel" -> 10. Buat fungsi
// `fn tambah_stok(map: &mut HashMap<String, u32>, nama: &str, jumlah: u32)`
// yang memakai `entry(nama.to_string()).or_insert(0)` lalu menambah nilai
// sebanyak `jumlah`. Panggil untuk "apel" (tambah 5) dan "jeruk" (tambah 7),
// lalu cetak isi map.

// === Soal 057 | Tipe 2 | HashMaps | Menengah ===
// Perbaiki error kompilasi berikut agar entry dapat menambah nilai awal bila
// kunci belum ada, tanpa mengubah tipe map.
//
// let mut map: HashMap<String, i32> = HashMap::new();
// map.entry("a").or_insert(0);
// println!("{:?}", map);

// === Soal 058 | Tipe 1 | HashMaps | Menengah ===
// Buat String "rust itu seru". Hitung frekuensi setiap karakter (termasuk spasi)
// ke dalam HashMap<char, u32> memakai iterasi `for c in teks.chars()` dan
// `entry(c).or_insert(0)`. Cetak jumlah karakter unik (map.len()) dan isi map.

// === Soal 059 | Tipe 2 | HashMaps | Menengah ===
// Kode berikut panic saat dijalankan karena mengakses kunci yang tidak ada
// dengan operator indeks. Perbaiki agar program mencetak "tidak ada" untuk
// kunci "b" tanpa panic.
//
// let mut map = HashMap::new();
// map.insert("a", 1);
// println!("{}", map["b"]);

// === Soal 060 | Tipe 1 | HashMaps | Menengah ===
// Buat HashMap `poin` berisi "Ani" -> 10 dan "Budi" -> 20. Buat fungsi
// `fn bonus(map: &mut HashMap<String, u32>, nama: &str, tambahan: u32)` yang
// hanya menambah nilai jika kunci sudah ada (gunakan `get_mut`), dan tidak
// melakukan apa pun jika kunci tidak ada. Panggil untuk "Ani" dan "Citra",
// lalu cetak isi map.

// === Soal 061 | Tipe 2 | HashMaps | Menengah ===
// Perbaiki error kompilasi berikut agar nilai String di dalam map dapat diubah.
//
// let mut map = HashMap::new();
// map.insert(String::from("x"), String::from("y"));
// let val = map.get("x").unwrap();
// val.push_str("z");
// println!("{:?}", map);

// === Soal 062 | Tipe 1 | HashMaps | Menengah ===
// Buat HashMap<String, (u32, u32)> `nilai` berisi "Ani" -> (80, 90) dan
// "Budi" -> (70, 60), dengan tuple berarti (tugas, ujian). Buat fungsi
// `fn rata_rata(map: &HashMap<String, (u32, u32)>, nama: &str) -> Option<f64>`
// yang mengembalikan rata-rata dua nilai atau None jika nama tidak ada. Uji
// untuk "Ani" dan "Citra", tampilkan hasilnya dengan if let.

// === Soal 063 | Tipe 2 | HashMaps | Menengah ===
// Program berikut mencetak 2, padahal nilai lama untuk kunci "a" seharusnya
// tidak tertimpa oleh insert kedua. Perbaiki agar nilai "a" tetap 1 tanpa
// menghapus insert kedua secara total (insert kedua harus mengabaikan kunci
// yang sudah ada).
//
// let mut map = HashMap::new();
// map.insert("a", 1);
// map.insert("a", 2);
// println!("{}", map["a"]);

// === Soal 064 | Tipe 2 | HashMaps | Menengah ===
// Perbaiki error kompilasi berikut agar map dapat diubah setelah iterasi
// selesai tanpa konflik peminjaman.
//
// let mut map = HashMap::new();
// map.insert("a", 1);
// for (k, v) in &map {
//     println!("{} {}", k, v);
//     map.insert("b", 2);
// }

// === Soal 065 | Tipe 1 | HashMaps | Menengah ===
// Buat dua HashMap<String, i32>: `map1` berisi "a" -> 10, "b" -> 20; `map2`
// berisi "b" -> 5, "c" -> 7. Gabungkan `map2` ke `map1`: jika kunci sudah ada
// di map1, tambahkan nilainya; jika belum, masukkan kunci dan nilainya. Cetak
// isi map1 setelah penggabungan.

// === Soal 066 | Tipe 2 | HashMaps | Menengah ===
// Perbaiki error kompilasi berikut agar HashMap dapat menyimpan kunci berupa
// nilai desimal dengan tepat tanpa mengubah maksud data.
//
// let mut harga = HashMap::new();
// harga.insert(1.5, "satu setengah");
// println!("{:?}", harga);


// ============================================================================
// BAGIAN SULIT (Soal 067 - 100)
// ============================================================================

// ============================================================================
// BAGIAN SULIT: STRING (Soal 067 - 077)
// ============================================================================

// === Soal 067 | Tipe 2 | String | Sulit ===
// Kode berikut panic saat dijalankan pada string multi-byte. Perbaiki fungsi
// `potong` agar selalu mengembalikan potongan UTF-8 yang valid dan tidak
// pernah panic untuk nilai n berapa pun (termasuk n melebihi panjang string).
//
// fn potong(s: &str, n: usize) -> &str {
//     &s[..n]
// }
// let s = "日本語";
// println!("{}", potong(s, 2));
// println!("{}", potong(s, 100));

// === Soal 068 | Tipe 1 | String | Sulit ===
// Buat fungsi `fn aman(s: &str, maks_byte: usize) -> String` yang mengembalikan
// salinan String dari prefix `s` paling banyak `maks_byte` byte tanpa memotong
// karakter UTF-8. Gunakan `is_char_boundary` untuk menyesuaikan indeks, lalu
// `s[..indeks].to_string()`. Uji dengan "éclipse" dan maks 3, serta "Rust"
// dan maks 10. Cetak hasil dan panjang byte masing-masing.

// === Soal 069 | Tipe 2 | String | Sulit ===
// Perbaiki error kompilasi berikut agar String dapat dibalik dengan aman.
//
// let mut s = String::from("abc");
// for c in s.chars().rev() {
//     s.push(c);
// }
// println!("{}", s);

// === Soal 070 | Tipe 1 | String | Sulit ===
// Buat fungsi `fn geser(s: &str, langkah: u8) -> String` yang menggeser setiap
// huruf kecil a-z maju sebanyak `langkah` dengan wrap (z + 1 -> a), membiarkan
// karakter lain tetap. Implementasikan dengan loop `for c in s.chars()` tanpa
// closures/iterator lanjutan. Uji `geser("abc xyz", 1)` -> "bcd yza", lalu
// cetak hasilnya.

// === Soal 071 | Tipe 2 | String | Sulit ===
// Perbaiki error kompilasi berikut agar program dapat mencetak gabungan dan
// String asli `s1` tanpa mengubah hasil penggabungan.
//
// let s1 = String::from("ha");
// let s2 = "ha";
// let s3 = s1 + s2;
// println!("{} {}", s1, s3);

// === Soal 072 | Tipe 1 | String | Sulit ===
// Buat String "éé". Cetak `.len()` (byte) dan jumlah karakter memakai loop
// `for _ in teks.chars()` (hitung manual). Lalu iterasi
// `for (indeks_byte, c) in teks.char_indices()` dan cetak "byte <indeks>: <c>".
// Jelaskan dalam komentar singkat mengapa `.len()` berbeda dari jumlah karakter.

// === Soal 073 | Tipe 2 | String | Sulit ===
// Perbaiki error kompilasi berikut agar fungsi mengembalikan String yang berisi
// karakter pertama tanpa referensi ke data lokal.
//
// fn huruf_pertama(s: &str) -> &str {
//     let chars: Vec<char> = s.chars().collect();
//     let c = chars[0].to_string();
//     &c[..]
// }
// let hasil = huruf_pertama("Rust");
// println!("{}", hasil);

// === Soal 074 | Tipe 1 | String | Sulit ===
// Buat fungsi `fn rapikan(s: &str) -> String` yang menghapus spasi berlebih di
// awal/akhir dan mengubah beberapa spasi berurutan menjadi satu spasi.
// Implementasikan manual dengan loop `for c in s.chars()` dan String builder,
// tanpa `.split_whitespace()`/closures. Uji `"  halo   dunia  "` -> "halo dunia"
// dan `"satu"` -> "satu".

// === Soal 075 | Tipe 2 | String | Sulit ===
// Kode berikut panic saat dijalankan karena `remove(1)` bukan batas karakter
// UTF-8 yang valid pada string "éclair". Perbaiki agar program menghapus
// karakter kedua ('c') dengan benar dan mencetak string hasilnya.
//
// let mut s = String::from("éclair");
// s.remove(1);
// println!("{}", s);

// === Soal 076 | Tipe 1 | String | Sulit ===
// Buat fungsi `fn kuat(s: &str) -> bool` yang memeriksa: jumlah karakter >= 8,
// memiliki minimal satu huruf kecil, satu huruf besar, satu digit, dan satu
// karakter non-alfanumerik. Gunakan loop `for c in s.chars()` dengan pengecekan
// manual, tanpa closures. Uji dengan "Rust2026!" dan "rustsaja", cetak hasilnya.

// === Soal 077 | Tipe 2 | String | Sulit ===
// Perbaiki error kompilasi berikut agar literal teks dapat ditambah teks lain
// dan hasilnya dapat dicetak.
//
// let s = "halo";
// s.push_str(" dunia");
// println!("{}", s);


// ============================================================================
// BAGIAN SULIT: VECTORS (Soal 078 - 088)
// ============================================================================

// === Soal 078 | Tipe 1 | Vectors | Sulit ===
// Buat struct `Tumpukan { data: Vec<i32> }` dengan associated function
// `fn baru() -> Self`, method `fn dorong(&mut self, nilai: i32)`,
// `fn ambil(&mut self) -> Option<i32>` (pop), dan
// `fn puncak(&self) -> Option<&i32>` (peek). Uji: dorong 10, 20, 30; puncak;
// ambil dua kali; cetak hasil tiap operasi dan isi tumpukan akhir.

// === Soal 079 | Tipe 2 | Vectors | Sulit ===
// Kode berikut dapat panic karena indeks bergeser setelah `remove`. Perbaiki
// agar semua elemen genap terhapus dan tidak pernah out of bounds.
//
// let mut v = vec![1, 2, 3, 4];
// for i in 0..v.len() {
//     if v[i] % 2 == 0 {
//         v.remove(i);
//     }
// }
// println!("{:?}", v);

// === Soal 080 | Tipe 1 | Vectors | Sulit ===
// Buat fungsi `fn unik(data: &[i32]) -> Vec<i32>` yang mempertahankan urutan
// kemunculan pertama tanpa HashSet. Gunakan loop `for &x in data` dan cek
// manual apakah x sudah ada di vector hasil. Uji dengan
// `[1, 2, 2, 3, 1, 4, 4]` dan cetak hasilnya.

// === Soal 081 | Tipe 2 | Vectors | Sulit ===
// Perbaiki error kompilasi berikut agar elemen pertama dapat diambil tanpa
// memindahkan seluruh String dan vector tetap bisa dipakai.
//
// let v = vec![String::from("a"), String::from("b")];
// let pertama = v[0];
// println!("{} {:?}", pertama, v);

// === Soal 082 | Tipe 1 | Vectors | Sulit ===
// Buat fungsi `fn putar_kiri<T>(data: &mut [T], k: usize)` yang memutar slice
// ke kiri sebanyak `k` posisi secara in-place tanpa Vec tambahan. Gunakan
// helper pembalik slice (`fn balik<T>(data: &mut [T], awal: usize, akhir: usize)`)
// dan tiga kali pembalikan. Uji dengan `[1, 2, 3, 4, 5]`, k = 2, lalu cetak
// hasilnya (harus [3, 4, 5, 1, 2]).

// === Soal 083 | Tipe 2 | Vectors | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah signature fungsi `jumlah`.
//
// fn jumlah(v: &[i32]) -> i32 {
//     let mut total = 0;
//     for x in v {
//         total += x;
//     }
//     total
// }
// let data = vec![1, 2, 3];
// println!("{}", jumlah(data));

// === Soal 084 | Tipe 1 | Vectors | Sulit ===
// Buat fungsi `fn gabung_urut(a: &[i32], b: &[i32]) -> Vec<i32>` yang
// menggabungkan dua slice yang sudah terurut menaik menjadi Vec terurut baru
// memakai dua pointer indeks (tanpa `.sort()`). Uji dengan `[1, 3, 5]` dan
// `[2, 4, 6]`, lalu cetak hasilnya.

// === Soal 085 | Tipe 2 | Vectors | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan operasi.
//
// let mut v = vec![1, 2, 3];
// let a = v.first_mut().unwrap();
// v.push(4);
// *a += 1;
// println!("{}", a);

// === Soal 086 | Tipe 1 | Vectors | Sulit ===
// Buat fungsi `fn jendela_maks(data: &[i32], ukuran: usize) -> Option<(usize, i32)>`
// yang mengembalikan (indeks_awal, jumlah) jendela berukuran `ukuran` dengan
// jumlah terbesar. Kembalikan None jika ukuran 0 atau ukuran > data.len().
// Implementasikan dengan loop bersarang biasa tanpa closures. Uji dengan
// `[2, 1, 5, 1, 3, 2]` dan ukuran 3, lalu cetak hasilnya dengan if let.

// === Soal 087 | Tipe 2 | Vectors | Sulit ===
// Perbaiki error kompilasi berikut agar vector `daftar` dapat dipakai lagi
// setelah semua bentuk diproses.
//
// enum Bentuk {
//     Lingkaran(f64),
//     Persegi(f64),
// }
// let daftar = vec![Bentuk::Lingkaran(2.0), Bentuk::Persegi(3.0)];
// for b in daftar {
//     match b {
//         Bentuk::Lingkaran(r) => println!("lingkaran {}", r),
//         Bentuk::Persegi(s) => println!("persegi {}", s),
//     }
// }
// println!("jumlah bentuk: {}", daftar.len());

// === Soal 088 | Tipe 1 | Vectors | Sulit ===
// Buat struct `Antrean { data: Vec<String> }` dengan associated function
// `fn baru() -> Self`, method `fn masuk(&mut self, nama: &str)`,
// `fn keluar(&mut self) -> Option<String>` (mengambil dari depan dan
// menggeser sisa elemen), serta `fn kosong(&self) -> bool`. Uji: masuk "Ani",
// "Budi", "Citra"; keluar sekali dan tampilkan hasilnya dengan if let; cetak
// isi antrean dan status kosongnya.


// ============================================================================
// BAGIAN SULIT: HASHMAPS (Soal 089 - 100)
// ============================================================================

// === Soal 089 | Tipe 1 | HashMaps | Sulit ===
// Buat fungsi `fn hitung_kata(teks: &str) -> HashMap<String, u32>` yang
// menghitung frekuensi setiap kata dengan `teks.split_whitespace()` dan
// `entry(kata.to_string()).or_insert(0)`. Panggil dengan
// "halo dunia halo rust dunia halo", lalu cetak semua pasangan kata dan
// jumlahnya.

// === Soal 090 | Tipe 2 | HashMaps | Sulit ===
// Perbaiki error kompilasi berikut agar nilai dari `or_insert` dapat
// disimpan ke variabel `x` bertipe i32 lalu dicetak.
//
// let mut map: HashMap<String, i32> = HashMap::new();
// map.insert(String::from("a"), 1);
// let x: i32 = map.entry(String::from("a")).or_insert(0);
// println!("{}", x);

// === Soal 091 | Tipe 1 | HashMaps | Sulit ===
// Buat HashMap<String, (u32, u32)> `rekap` untuk menyimpan (total_skor,
// jumlah_data). Buat array `data = [("Ani", 80), ("Budi", 90), ("Ani", 70),
// ("Budi", 60), ("Ani", 60)]`. Iterasi array, perbarui total dan jumlah_data
// memakai `entry(nama.to_string()).or_insert((0, 0))`. Setelah itu iterasi map
// untuk mencetak rata-rata tiap nama dan cari nama dengan rata-rata tertinggi,
// lalu cetak namanya.

// === Soal 092 | Tipe 2 | HashMaps | Sulit ===
// Perbaiki error kompilasi berikut agar kunci String dapat dipakai masuk ke
// map tanpa dipindahkan lebih dari sekali.
//
// let k = String::from("kunci");
// let mut map: HashMap<String, i32> = HashMap::new();
// map.entry(k).or_insert(0);
// map.entry(k).or_insert(1);
// println!("{:?}", map);

// === Soal 093 | Tipe 1 | HashMaps | Sulit ===
// Buat HashMap `skor` berisi "Ani" -> 70, "Budi" -> 80, "Citra" -> 90.
// Tambahkan 10 ke SEMUA nilai memakai loop `for (_, v) in skor.iter_mut()`
// (atau `for (_, v) in &mut skor`) dengan `*v += 10`. Cetak isi map setelah
// perubahan dan cetak total semua nilai.

// === Soal 094 | Tipe 2 | HashMaps | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan operasi pada map.
//
// let mut groups: HashMap<String, Vec<String>> = HashMap::new();
// groups.insert(String::from("a"), Vec::new());
// groups.get_mut("a").unwrap().push(String::from("x"));
// let v = groups.get("a").unwrap();
// groups.insert(String::from("b"), Vec::new());
// println!("{:?}", v);

// === Soal 095 | Tipe 1 | HashMaps | Sulit ===
// Buat array angka `[3, 1, 3, 2, 3, 1]`. Hitung frekuensi setiap angka ke
// HashMap<i32, u32>, lalu cari angka dengan frekuensi tertinggi memakai loop
// manual. Simpan hasilnya sebagai Option<(i32, u32)> dan cetak dengan if let.
// Jika ada seri, pilih yang pertama ditemukan saat iterasi map.

// === Soal 096 | Tipe 2 | HashMaps | Sulit ===
// Perbaiki error kompilasi berikut agar nilai kunci "b" dapat ditambah jika
// kunci tersebut ada.
//
// let mut map = HashMap::new();
// map.insert("a", 1);
// if let Some(v) = map.get("b") {
//     *v += 1;
// }
// println!("{:?}", map);

// === Soal 097 | Tipe 1 | HashMaps | Sulit ===
// [materi baru: HashSet]
// Buat HashMap<String, i32> `nilai` berisi "Ani" -> 80, "Budi" -> 90,
// "Citra" -> 80, "Dedi" -> 70. Kumpulkan semua NILAI unik ke dalam
// HashSet<i32> menggunakan loop `for (_, v) in &nilai`. Cetak isi himpunan
// dan jumlah nilai uniknya. Beri komentar singkat perbedaan kegunaan HashMap
// dan HashSet pada kasus ini.

// === Soal 098 | Tipe 2 | HashMaps | Sulit ===
// Perbaiki error kompilasi berikut agar nilai skor "Ani" dapat diambil sebagai
// u32 tanpa mengubah tipe data di map.
//
// let mut skor: HashMap<String, u32> = HashMap::new();
// skor.insert(String::from("Ani"), 90);
// let v: u32 = skor.get("Ani");
// println!("{}", v);

// === Soal 099 | Tipe 1 | HashMaps | Sulit ===
// Buat struktur nilai siswa `HashMap<String, Vec<u32>>`. Buat fungsi
// `fn tambah_skor(map: &mut HashMap<String, Vec<u32>>, nama: &str, skor: u32)`
// yang menambahkan skor ke entri nama (buat Vec kosong jika belum ada memakai
// entry/or_insert), dan fungsi
// `fn rata_rata(map: &HashMap<String, Vec<u32>>, nama: &str) -> Option<f64>`
// yang menghitung rata-rata dari slice Vec skor (None jika nama tidak ada;
// Some(0.0) jika daftar skor kosong). Uji tambah skor untuk "Ani" (80, 90) dan
// "Budi" (70). Cetak rata-rata keduanya serta "Citra" yang tidak ada.

// === Soal 100 | Tipe 2 | HashMaps | Sulit ===
// [materi baru: BTreeMap]
// Perbaiki error kompilasi berikut agar BTreeMap dapat diisi dan diiterasi
// tanpa konflik peminjaman.
//
// use std::collections::BTreeMap;
// let mut stok = BTreeMap::new();
// stok.insert(3, "tiga");
// stok.insert(1, "satu");
// stok.insert(2, "dua");
// for (k, v) in &stok {
//     println!("{} {}", k, v);
//     stok.insert(4, "empat");
// }

fn main() {}
