// ============================================================================
// LATIHAN RUST 100 SOAL: FLOW CONTROL, PATTERN MATCH, METHODS & ASSOCIATED FN
// Format header: // === Soal NNN | Tipe X | Topik | Kesulitan ===
// Tipe 1 = tulis kode sesuai instruksi.
// Tipe 2 = potongan kode error, temukan dan perbaiki error-nya.
// Semua soal berada di dalam komentar; fn main() tetap kosong di bawah.
// Tidak ada kunci jawaban di file ini.
// ============================================================================


// ============================================================================
// BAGIAN MUDAH (Soal 001 - 033)
// ============================================================================

// === Soal 001 | Tipe 1 | Flow Control | Mudah ===
// Buat variabel `angka: i32 = -7`. Dengan if / else if / else, cetak:
// "negatif" jika angka < 0, "nol" jika angka == 0, dan "positif" jika > 0.

// === Soal 002 | Tipe 2 | Flow Control | Mudah ===
// Kode berikut gagal dikompilasi. Perbaiki agar mencetak "lima" saat x bernilai 5.
//
// let x = 5;
// if x = 5 {
//     println!("lima");
// }

// === Soal 003 | Tipe 1 | Flow Control | Mudah ===
// Gunakan `for i in 1..=10`. Di dalam loop, jika i ganjil cetak "ganjil <i>",
// jika genap cetak "genap <i>". Setelah loop, cetak "selesai".

// === Soal 004 | Tipe 2 | Flow Control | Mudah ===
// Perbaiki error kompilasi berikut agar loop berjalan 5 kali dan mencetak 0..4.
//
// let i = 0;
// while i < 5 {
//     println!("{}", i);
//     i += 1;
// }

// === Soal 005 | Tipe 1 | Flow Control | Mudah ===
// Buat loop tak terbatas dengan `loop` untuk mencari bilangan pertama pada
// rentang 10..=100 yang habis dibagi 7. Keluarkan nilainya lewat `break nilai`
// dan simpan ke variabel `hasil`, lalu cetak hasil tersebut.

// === Soal 006 | Tipe 2 | Flow Control | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah tipe variabel `hasil`.
//
// let hasil: i32 = loop {
//     break "seratus";
// };
// println!("{}", hasil);

// === Soal 007 | Tipe 1 | Flow Control | Mudah ===
// Buat array `[4, 7, 10, 13, 16]`. Dengan loop `for x in data`, jumlahkan
// semua elemen kecuali 10 (lewati 10 dengan `continue`), lalu cetak totalnya.

// === Soal 008 | Tipe 2 | Flow Control | Mudah ===
// Perbaiki error kompilasi berikut agar mencetak setiap elemen array.
//
// let arr = [1, 2, 3];
// for i in 0..arr.len {
//     println!("{}", arr[i]);
// }

// === Soal 009 | Tipe 1 | Flow Control | Mudah ===
// Gunakan loop bersarang untuk mencetak tabel perkalian 3x3 dalam tiga baris.
// Setiap baris berisi hasil i * j (i dan j dari 1 sampai 3) dipisah spasi.

// === Soal 010 | Tipe 2 | Flow Control | Mudah ===
// Kode ini menyebabkan loop tak berujung. Perbaiki agar berhenti setelah
// mencetak 0 sampai 4, tanpa mengubah kondisi while.
//
// let mut i = 0;
// while i < 5 {
//     println!("{}", i);
// }

// === Soal 011 | Tipe 1 | Flow Control | Mudah ===
// Buat variabel `n = 5`. Gunakan `while n > 0` untuk mencetak hitung mundur
// 5, 4, 3, 2, 1, lalu setelah loop cetak "Berangkat!".


// === Soal 012 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut agar match mencakup semua kemungkinan nilai
// dan mencetak "lainnya" untuk nilai selain 1 dan 2.
//
// let angka = 3;
// match angka {
//     1 => println!("satu"),
//     2 => println!("dua"),
// }

// === Soal 013 | Tipe 1 | Pattern Match | Mudah ===
// Buat variabel `hari = 6`. Gunakan `match` pada hari: 1..=5 cetak "hari kerja",
// 6 dan 7 cetak "akhir pekan", nilai lain cetak "hari tidak valid".
// Gunakan wildcard `_` untuk nilai yang tidak valid.

// === Soal 014 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah hasil yang diharapkan.
//
// let n = 2;
// let teks = match n {
//     1 => "satu"
//     2 => "dua",
//     _ => "lain",
// };
// println!("{}", teks);

// === Soal 015 | Tipe 1 | Pattern Match | Mudah ===
// Buat variabel `kode = 2`. Gunakan match dengan pola alternatif `|`:
// 1 | 2 | 3 mencetak "kecil", 4 | 5 mencetak "sedang", selain itu "besar".

// === Soal 016 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut agar `hasil` bertipe sama di semua cabang.
//
// let n = 1;
// let hasil = match n {
//     1 => "satu",
//     _ => 0,
// };
// println!("{}", hasil);

// === Soal 017 | Tipe 1 | Pattern Match | Mudah ===
// Buat variabel `huruf = 'e'`. Dengan match, cetak "vokal" untuk a/i/u/e/o
// (gunakan pola alternatif `|`), cetak "konsonan" untuk huruf alfabet lain,
// dan "bukan huruf" untuk karakter selain 'a'..='z' dan 'A'..='Z'.

// === Soal 018 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut. Program harus tetap membedakan angka
// lebih dari 5, kurang dari 5, dan tepat 5.
//
// let n = 10;
// match n {
//     x if x > 5 => println!("besar: {}", x),
//     x if x < 5 => println!("kecil: {}", x),
// }

// === Soal 019 | Tipe 1 | Pattern Match | Mudah ===
// Buat variabel `nilai = 7`. Gunakan `match` dengan binding `@` untuk menangkap
// angka pada rentang 1..=10 ke variabel `n` lalu cetak "nilai n di rentang".
// Untuk nilai 0 cetak "nol", selain itu cetak "di luar rentang".

// === Soal 020 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut agar match menangani semua karakter.
//
// let huruf = 'a';
// match huruf {
//     'a'..='z' => println!("kecil"),
//     'A'..='Z' => println!("besar"),
// }

// === Soal 021 | Tipe 1 | Pattern Match | Mudah ===
// Buat tuple `pasangan = (200, "OK")`. Gunakan match pada tuple tersebut:
// (200, "OK") cetak "sukses", (404, _) cetak "tidak ditemukan",
// (kode, pesan) cetak "kode kode: pesan".

// === Soal 022 | Tipe 2 | Pattern Match | Mudah ===
// Perbaiki error kompilasi berikut agar field struct dapat didestruksi dengan
// benar dan mencetak kedua koordinat.
//
// struct Titik {
//     x: i32,
//     y: i32,
// }
// let t = Titik { x: 1, y: 2 };
// match t {
//     Titik { x, z } => println!("{} {}", x, z),
// }


// === Soal 023 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat struct `Persegi { sisi: u32 }`. Di blok impl, buat method `luas(&self)`
// mengembalikan u32 dan `keliling(&self)` mengembalikan u32. Buat satu instance
// dengan sisi 4, lalu cetak kedua hasilnya.

// === Soal 024 | Tipe 2 | Methods & Associated Functions | Mudah ===
// Perbaiki error kompilasi berikut agar `suara` dapat mencetak nama kucing.
//
// struct Kucing {
//     nama: String,
// }
// impl Kucing {
//     fn suara() {
//         println!("{} mengeong", self.nama);
//     }
// }
// let k = Kucing { nama: String::from("Milo") };
// k.suara();

// === Soal 025 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat struct `Buku { judul: String, halaman: u32 }`. Buat associated function
// `baru(judul: &str, halaman: u32) -> Self` yang mengisi field judul dari &str.
// Panggil `Buku::baru("Rust Dasar", 250)` lalu cetak judul dan halamannya.

// === Soal 026 | Tipe 2 | Methods & Associated Functions | Mudah ===
// Perbaiki error kompilasi berikut tanpa mengubah signature fungsi `baru`.
//
// struct Buku {
//     judul: String,
// }
// impl Buku {
//     fn baru(judul: &str) -> Buku {
//         Buku { judul: judul.to_string() }
//     }
// }
// let b = Buku::baru(String::from("Rust"));
// println!("{}", b.judul);

// === Soal 027 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat struct `Dompet { saldo: u32 }` dengan method `tambah(&mut self, jumlah: u32)`
// yang menambah saldo, dan `kurangi(&mut self, jumlah: u32)` yang mengurangi
// saldo hanya jika saldo >= jumlah. Buat dompet saldo 100, tambah 50, kurangi
// 30, kurangi 200, lalu cetak saldo akhirnya.

// === Soal 028 | Tipe 2 | Methods & Associated Functions | Mudah ===
// Perbaiki error kompilasi berikut agar penghitung bertambah menjadi 1.
//
// struct Penghitung {
//     nilai: i32,
// }
// impl Penghitung {
//     fn tambah(&mut self) {
//         self.nilai += 1;
//     }
// }
// let p = Penghitung { nilai: 0 };
// p.tambah();
// println!("{}", p.nilai);

// === Soal 029 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat enum `Lampu { Nyala, Mati }`. Implementasikan method `status(&self) -> &str`
// yang mengembalikan "nyala" atau "mati" memakai match. Buat variabel lampu
// bernilai `Lampu::Nyala`, cetak statusnya, lalu buat juga yang `Lampu::Mati`.

// === Soal 030 | Tipe 2 | Methods & Associated Functions | Mudah ===
// Perbaiki error kompilasi berikut agar method `pakai` bisa dipanggil dua kali.
//
// struct Pena {
//     tinta: u32,
// }
// impl Pena {
//     fn pakai(self) {
//         println!("Tinta tersisa {}", self.tinta);
//     }
// }
// let p = Pena { tinta: 10 };
// p.pakai();
// p.pakai();

// === Soal 031 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat struct `Suhu { celsius: f64 }`. Buat associated function
// `dari_fahrenheit(f: f64) -> Self` dan method `ke_fahrenheit(&self) -> f64`.
// Rumus: F = C * 9.0 / 5.0 + 32.0. Buat suhu dari 212 Fahrenheit, lalu cetak
// nilai celsius dan fahrenheit-nya.

// === Soal 032 | Tipe 2 | Methods & Associated Functions | Mudah ===
// Perbaiki error kompilasi berikut agar method `luas` mengembalikan hasil
// perkalian sisi dengan sisi.
//
// struct Persegi {
//     sisi: i32,
// }
// impl Persegi {
//     fn luas(&self) -> i32 {
//         self.sisi * self.sisi;
//     }
// }
// let p = Persegi { sisi: 5 };
// println!("{}", p.luas());

// === Soal 033 | Tipe 1 | Methods & Associated Functions | Mudah ===
// Buat struct `Titik { x: i32, y: i32 }`. Buat method `geser(&mut self, dx: i32, dy: i32)`
// yang menambah x dan y, serta `info(&self) -> String` yang mengembalikan teks
// "(x, y)" memakai format!. Uji dengan titik (2, 3), geser (4, -1), lalu cetak info.


// ============================================================================
// BAGIAN MENENGAH (Soal 034 - 067)
// ============================================================================

// === Soal 034 | Tipe 1 | Flow Control | Menengah ===
// Buat array `[2, 3, 4, 5]`. Gunakan loop berlabel `'luar` bersarang untuk
// mencari pasangan (a, b) dari array tersebut yang hasil kalinya 12. Saat
// ditemukan, hentikan kedua loop dengan `break 'luar (a, b)` dan simpan ke
// variabel `pasangan`, lalu cetak kedua nilainya.

// === Soal 035 | Tipe 2 | Flow Control | Menengah ===
// Kode berikut hanya menghentikan loop dalam, sehingga loop luar terus berjalan.
// Perbaiki agar kedua loop berhenti segera setelah hasil ditemukan.
//
// let mut hasil = 0;
// 'luar: for i in 1..=5 {
//     for j in 1..=5 {
//         if i * j == 6 {
//             hasil = i * j;
//             break;
//         }
//     }
// }
// println!("{}", hasil);

// === Soal 036 | Tipe 1 | Flow Control | Menengah ===
// Buat array `[5, -2, 8, 0, 7]`. Gunakan `while` dengan indeks untuk mencari
// elemen negatif pertama. Hentikan loop dengan `break` yang mengembalikan
// indeks elemen negatif tersebut, simpan ke `posisi`, lalu cetak posisinya.
// Jika tidak ada, loop selesai dengan indeks sama dengan panjang array.

// === Soal 037 | Tipe 2 | Flow Control | Menengah ===
// Perbaiki error kompilasi berikut agar program menjumlahkan 1+2+4+5 = 12.
//
// let mut total = 0;
// for i in 1..=5 {
//     if i == 3 {
//         continue 0;
//     }
//     total += i;
// }
// println!("{}", total);

// === Soal 038 | Tipe 1 | Flow Control | Menengah ===
// Buat array `[4, 6, 9, 11, 15, 21]`. Gunakan `loop` dengan indeks untuk mencari
// bilangan ganjil yang habis dibagi 3. Saat ditemukan, `break` dengan nilai
// bilangan tersebut. Simpan ke `ditemukan` dan cetak. Jika tidak ada, gunakan
// nilai -1 lewat kondisi fail-safe sebelum break.

// === Soal 039 | Tipe 2 | Flow Control | Menengah ===
// Perbaiki error kompilasi berikut agar total berisi 15.
//
// let total = 0;
// for i in 1..=5 {
//     total += i;
// }
// println!("{}", total);

// === Soal 040 | Tipe 1 | Flow Control | Menengah ===
// Buat variabel `a = 12` dan `b = 9`. Gunakan if expression untuk memilih nilai
// terbesar ke variabel `maks`. Lalu buat loop `for i in 1..=maks` yang hanya
// mencetak i jika i habis dibagi 3.

// === Soal 041 | Tipe 2 | Flow Control | Menengah ===
// Kode ini tidak pernah berhenti. Perbaiki agar berhenti tepat setelah
// mencetak angka 5.
//
// let mut n = 0;
// loop {
//     n += 1;
//     if n == 5 {
//         println!("{}", n);
//     }
// }

// === Soal 042 | Tipe 1 | Flow Control | Menengah ===
// Buat array `[10, 20, 30, 40, 50]`. Iterasi dengan indeks memakai `for i in 0..data.len()`.
// Jika nilai elemen lebih besar dari (i * 20), cetak "naik di i: nilai".
// Jika tidak, cetak "turun di i: nilai".

// === Soal 043 | Tipe 2 | Flow Control | Menengah ===
// Perbaiki error kompilasi berikut agar program mencetak "besar" sekali.
//
// let x = 3;
// if x > 2 {
//     break;
// }
// println!("besar");

// === Soal 044 | Tipe 1 | Flow Control | Menengah ===
// Buat variabel `total = 0` dan `terakhir = 0`. Gunakan `for i in 1..=100`:
// jika i genap, `continue`. Tambahkan i ke total dan simpan i ke terakhir.
// Jika total sudah lebih dari 30, `break`. Setelah loop cetak total dan terakhir.

// === Soal 045 | Tipe 2 | Flow Control | Menengah ===
// Perbaiki error kompilasi berikut agar nilai terakhir i tetap dapat dicetak
// setelah loop selesai.
//
// for i in 1..=5 {
//     println!("{}", i);
// }
// println!("nilai akhir: {}", i);


// === Soal 046 | Tipe 2 | Pattern Match | Menengah ===
// Perbaiki error kompilasi berikut agar match dapat memeriksa enum yang
// direferensikan dan tetap mencetak arah yang benar.
//
// enum Arah { Atas, Bawah }
// let a = Arah::Atas;
// match &a {
//     Arah::Atas => println!("atas"),
//     Arah::Bawah => println!("bawah"),
// }

// === Soal 047 | Tipe 1 | Pattern Match | Menengah ===
// Buat enum `Pembayaran { Tunai(f64), Kartu(String, f64), Qris }`. Buat array
// berisi tiga varian tersebut. Gunakan `for p in &daftar` dan `match p` untuk
// mencetak: nama metode dan nominal, misal "Tunai: 50000", "Kartu: 75000",
// "Qris: tanpa detail". Untuk Kartu, destructure nomor kartu dan nominalnya.

// === Soal 048 | Tipe 1 | Pattern Match | Menengah ===
// Buat variabel `n = 8`. Gunakan match dengan binding `@` dan guard:
// `x @ 1..=10 if x % 2 == 0` cetak "genap kecil: x",
// `x @ 1..=10` cetak "kecil: x", `x @ 11..=20` cetak "sedang: x",
// lainnya cetak "besar: x".

// === Soal 049 | Tipe 2 | Pattern Match | Menengah ===
// Perbaiki error kompilasi berikut. Guard seharusnya memeriksa apakah jumlah
// kedua angka lebih besar dari 10.
//
// let pasangan = (5, 10);
// match pasangan {
//     (x, y) if x + y => println!("lebih dari sepuluh"),
//     _ => println!("lainnya"),
// }

// === Soal 050 | Tipe 1 | Pattern Match | Menengah ===
// Buat struct `Alamat { kota: String, kode_pos: u32 }` dan struct
// `Pengguna { nama: String, alamat: Alamat }`. Buat satu instance, lalu match
// struct Pengguna dengan pola bertingkat. Gunakan `..` untuk mengabaikan field
// yang tidak dibutuhkan. Cetak nama dan kota.

// === Soal 051 | Tipe 2 | Pattern Match | Menengah ===
// Perbaiki error kompilasi berikut agar kode berjalan tanpa partial move.
//
// let data = Some(String::from("abc"));
// match data {
//     Some(s) => println!("isi: {}", s),
//     None => {}
// }
// println!("{:?}", data);

// === Soal 052 | Tipe 1 | Pattern Match | Menengah ===
// Buat variabel `skor: u8 = 78`. Gunakan match dengan range pattern dan guard:
// 0..=49 cetak "E", 50..=59 cetak "D", 60..=74 cetak "C", skor 75..=100
// dengan syarat skor >= 90 cetak "A", selain itu cetak "B". Pastikan `_`
// menangani nilai > 100.

// === Soal 053 | Tipe 2 | Pattern Match | Menengah ===
// Perbaiki error kompilasi berikut agar semua varian enum tertangani.
//
// enum Level { Rendah, Sedang, Tinggi }
// let l = Level::Sedang;
// let kode = match l {
//     Level::Rendah => 1,
//     Level::Sedang => 2,
// };
// println!("{}", kode);

// === Soal 054 | Tipe 1 | Pattern Match | Menengah ===
// Buat array `[1, 2, 3, 4, 5, 6]`. Gunakan `for &x in &data` (atau iterasi
// biasa) lalu `match x`: 1 | 3 | 5 cetak "ganjil: x", 2 | 4 | 6 cetak
// "genap: x", lainnya cetak "lain: x". Jumlahkan nilai ganjil ke total ganjil
// dan genap ke total genap, lalu cetak keduanya setelah loop.

// === Soal 055 | Tipe 2 | Pattern Match | Menengah ===
// Perbaiki error kompilasi berikut agar angka 7 masuk ke kategori kecil.
//
// let n = 7;
// match n {
//     "1"..="10" => println!("kecil"),
//     _ => println!("lain"),
// }

// === Soal 056 | Tipe 1 | Pattern Match | Menengah ===
// Buat struct `Titik { x: i32, y: i32 }`. Buat instance `Titik { x: 0, y: 5 }`.
// Gunakan match dengan destructuring field dan guard:
// jika x == 0 && y == 0 cetak "origin"; jika x == 0 cetak "di sumbu y: y";
// jika y == 0 cetak "di sumbu x: x"; jika tidak cetak "kuadran".


// === Soal 057 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat struct `Rekening { saldo: i64 }`. Buat method:
// - `setor(&mut self, jumlah: i64)` menambah saldo jika jumlah > 0
// - `tarik(&mut self, jumlah: i64) -> Option<i64>` mengembalikan Some(sisa)
//   jika saldo cukup dan jumlah > 0, atau None jika tidak (saldo tak berubah)
// - `saldo(&self) -> i64`
// Uji setor 1000, tarik 400, tarik 2000, lalu tampilkan hasil tarik kedua
// menggunakan match/if let dan cetak saldo akhir.

// === Soal 058 | Tipe 2 | Methods & Associated Functions | Menengah ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan pemanggilan method.
//
// struct Dompet {
//     saldo: i32,
// }
// impl Dompet {
//     fn info(&self) -> &i32 {
//         &self.saldo
//     }
//     fn tambah(&mut self, jumlah: i32) {
//         self.saldo += jumlah;
//     }
// }
// let mut d = Dompet { saldo: 100 };
// let r = d.info();
// d.tambah(50);
// println!("{}", r);

// === Soal 059 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat struct `Tiket { harga: u32, kategori: String }`. Buat method
// `harga_akhir(&self) -> u32` yang mengembalikan harga * 2 jika kategori == "VIP",
// dan harga biasa jika bukan. Buat juga method `konsumsi(self) -> String` yang
// mengembalikan String berisi kategori dan harga akhir. Panggil harga_akhir
// terlebih dahulu, lalu panggil konsumsi sebagai pemanggilan terakhir.

// === Soal 060 | Tipe 2 | Methods & Associated Functions | Menengah ===
// Perbaiki error kompilasi berikut agar associated function `baru` valid.
//
// struct Kotak {
//     isi: i32,
// }
// impl Kotak {
//     fn baru(isi: i32) -> Self {
//         self { isi }
//     }
// }
// let k = Kotak::baru(7);
// println!("{}", k.isi);

// === Soal 061 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat struct `Timer { detik: u32, batas: u32 }`. Buat associated function
// `baru(batas: u32) -> Self` dengan detik 0. Buat method `tick(&mut self)`
// yang menambah detik, dan `selesai(&self) -> bool` yang benar jika detik >= batas.
// Jalankan loop `while !t.selesai()` yang memanggil `t.tick()` dan mencetak
// "tick <detik>". Setelah selesai cetak "Selesai di detik <detik>".

// === Soal 062 | Tipe 2 | Methods & Associated Functions | Menengah ===
// Perbaiki error kompilasi berikut agar associated function `lulus` valid.
//
// struct Siswa {
//     nilai: u32,
// }
// impl Siswa {
//     fn lulus() -> bool {
//         self.nilai >= 75
//     }
// }

// === Soal 063 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat struct `Matriks { isi: [[i32; 3]; 3] }`. Buat associated function
// `nol() -> Self` dengan semua 0. Buat method:
// - `set(&mut self, baris: usize, kolom: usize, nilai: i32) -> bool` (false jika
//   indeks di luar 0..3 tanpa mengubah apa pun, true jika berhasil mengisi)
// - `baris(&self, idx: usize) -> Option<&[i32]>` mengembalikan slice baris atau None
// Uji isi beberapa sel, coba set di luar batas, lalu tampilkan satu baris
// memakai if let dan slice debug print.

// === Soal 064 | Tipe 2 | Methods & Associated Functions | Menengah ===
// Perbaiki error kompilasi berikut agar `nama` mengembalikan teks yang valid.
//
// struct Siswa {
//     nama: String,
// }
// impl Siswa {
//     fn nama(&self) -> &str {
//         let s = String::from("Ani");
//         &s
//     }
// }

// === Soal 065 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat struct `Counter { nilai: i32 }`. Tulis implementasinya dalam DUA blok
// `impl` terpisah: blok pertama berisi associated function `baru() -> Self`
// (nilai awal 0) dan method `tambah(&mut self)` (tambah 1); blok kedua berisi
// method `nilai(&self) -> i32` dan `reset(&mut self)`. Buat counter, tambah
// 3 kali, cetak nilai, reset, cetak nilai lagi.

// === Soal 066 | Tipe 2 | Methods & Associated Functions | Menengah ===
// Perbaiki error kompilasi berikut agar fungsi `cetak` bisa menampilkan
// hasil method `ganda` tanpa mengubah signature fungsi `cetak`.
//
// struct Nilai {
//     angka: i32,
// }
// impl Nilai {
//     fn ganda(&mut self) -> i32 {
//         self.angka * 2
//     }
// }
// fn cetak(n: &Nilai) {
//     println!("{}", n.ganda());
// }
// let n = Nilai { angka: 4 };
// cetak(&n);

// === Soal 067 | Tipe 1 | Methods & Associated Functions | Menengah ===
// Buat enum `Warna { Merah, Hijau, Biru }`. Buat associated function
// `dari_kode(kode: char) -> Option<Self>` yang mengembalikan Some(Warna sesuai)
// untuk 'm'/'M', 'h'/'H', 'b'/'B', dan None selain itu. Buat method
// `kode(&self) -> char` yang mengembalikan huruf kecil ('m', 'h', 'b').
// Uji dengan 'H', 'x', lalu tampilkan hasilnya memakai if let.


// ============================================================================
// BAGIAN SULIT (Soal 068 - 100)
// ============================================================================

// === Soal 068 | Tipe 1 | Flow Control | Sulit ===
// Buat array 2D `[[1, 2, 3], [4, 5, 6], [7, 8, 9]]`. Cari nilai 6 dengan
// loop berlabel `'cari`, simpan hasil `break 'cari (baris, kolom, nilai)`.
// Jika tidak ditemukan, simpan `(usize::MAX, usize::MAX, 0)`. Cetak ketiganya.
// Pastikan loop luar dan dalam benar-benar berhenti saat ditemukan.

// === Soal 069 | Tipe 2 | Flow Control | Sulit ===
// Perbaiki error kompilasi berikut agar continue menuju label loop luar.
//
// for i in 1..=3 {
//     for j in 1..=3 {
//         if j == 2 {
//             continue 'luar;
//         }
//         println!("{} {}", i, j);
//     }
// }

// === Soal 070 | Tipe 1 | Flow Control | Sulit ===
// Buat array `[true; 30]`. Tandai indeks 0 dan 1 sebagai false (bukan prima),
// lalu untuk i dari 2 sampai 29, jika masih true, tandai semua kelipatan i
// (mulai i*i) sebagai false memakai nested loop dengan `continue` bila perlu.
// Setelah itu cetak semua indeks yang masih true dalam satu baris dipisah spasi.

// === Soal 071 | Tipe 2 | Flow Control | Sulit ===
// Perbaiki error kompilasi berikut agar loop menghasilkan satu tipe nilai.
//
// let hasil = loop {
//     if true {
//         break 10;
//     } else {
//         break "sepuluh";
//     }
// };
// println!("{}", hasil);

// === Soal 072 | Tipe 1 | Flow Control | Sulit ===
// Buat array perintah `['+', '3', '+', '4', '-', '2', 'q']`. Buat variabel
// `total = 0` dan `i = 0`. Gunakan `loop`: baca perintah saat ini; jika 'q'
// `break` dengan nilai total; jika '+' simpan operator lalu i += 1 dan ambil
// angka (char -> digit angka) untuk ditambahkan; jika '-' kurangi. Keluarkan
// total lewat `break nilai` dan cetak hasilnya. Tangani seluruh pengambilan
// dua karakter per operasi dengan benar.

// === Soal 073 | Tipe 2 | Flow Control | Sulit ===
// Program ini mengalami loop tak berujung karena `continue` melewati
// pengurangan. Perbaiki agar mencetak bilangan ganjil 5, 3, 1 lalu berhenti.
//
// let mut i = 5;
// while i > 0 {
//     if i % 2 == 0 {
//         continue;
//     }
//     println!("{}", i);
//     i -= 1;
// }

// === Soal 074 | Tipe 1 | Flow Control | Sulit ===
// Buat fungsi `cari_valid(data: &[i32]) -> Option<i32>` yang memakai loop
// berlabel: mengembalikan Some(nilai) pertama yang berada di 10..=99 dan
// habis dibagi 3, atau None jika tidak ada. Panggil dengan array
// `[4, 15, 22, 27, 99]` dan `[1, 2, 3]`, lalu tampilkan masing-masing hasil
// dengan match (Some -> nilai, None -> "tidak ada").

// === Soal 075 | Tipe 2 | Flow Control | Sulit ===
// Kode berikut panic saat dijalankan karena indeks di luar batas. Perbaiki
// kondisi loop/penugasan agar tidak out of bounds dan tetap mengubah elemen
// setelah elemen genap menjadi 0 selama masih ada elemen berikutnya.
//
// let mut arr = [1, 2, 3, 4];
// for i in 0..arr.len() {
//     if arr[i] % 2 == 0 {
//         arr[i + 1] = 0;
//     }
// }
// println!("{:?}", arr);

// === Soal 076 | Tipe 1 | Flow Control | Sulit ===
// Buat array `[6, 7, 27, 1]`. Untuk setiap awal, hitung langkah Collatz
// memakai `while n != 1`: jika n genap n = n / 2, jika ganjil n = 3 * n + 1,
// tambah langkah setiap iterasi. Simpan langkah terbanyak dan angka awalnya,
// lalu cetak "angka <awal> butuh <langkah> langkah".

// === Soal 077 | Tipe 2 | Flow Control | Sulit ===
// Perbaiki error kompilasi berikut agar array nama dapat dicetak ulang
// setelah loop tanpa memindahkan kepemilikan array.
//
// let nama = [String::from("Ani"), String::from("Budi")];
// for n in nama {
//     println!("{}", n);
// }
// println!("{:?}", nama);

// === Soal 078 | Tipe 2 | Flow Control | Sulit ===
// Perbaiki error kompilasi berikut agar hasil berisi 6.
//
// let x = for i in 1..=3 {
//     break i * 2;
// };
// println!("{}", x);


// === Soal 079 | Tipe 1 | Pattern Match | Sulit ===
// Buat variabel `data: Option<(i32, Option<&str>)>` berisi
// `Some((5, Some("aktif")))`. Buat fungsi `ubah` atau langsung match bertingkat
// untuk menangani: None -> "kosong"; Some((n, None)) -> "angka n tanpa label";
// Some((n, Some(label))) jika n > 0 -> "positif n: label"; selain itu
// "tidak positif n: label". Buat juga variabel `kosong: Option<(i32, Option<&str>)> = None`
// dan matching terpisah, lalu cetak semua hasil.

// === Soal 080 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar pasangan angka dalam rentang dapat
// ditangkap dengan @ binding lalu dicetak.
//
// let pasangan = (3, 4);
// match pasangan {
//     (x, y) @ (1..=5, 1..=5) => println!("{} {}", x, y),
//     _ => println!("di luar rentang"),
// }

// === Soal 081 | Tipe 1 | Pattern Match | Sulit ===
// Buat fungsi `jenis_segitiga(a: u32, b: u32, c: u32) -> &'static str`.
// Gunakan match pada tuple `(a, b, c)` dengan guard untuk mengembalikan:
// "bukan segitiga" jika salah satu 0 atau tidak memenuhi jumlah dua sisi > sisi
// ketiga; "sama sisi" jika a==b && b==c; "sama kaki" jika ada dua sisi sama;
// "siku-siku" jika a*a + b*b == c*c atau kombinasi sisi lain; selain itu
// "sembarang". Uji dengan (3, 4, 5), (2, 2, 2), (3, 3, 4), (1, 2, 3).

// === Soal 082 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar semua cabang valid dan variabel yang
// dicetak memang terikat pada cabangnya.
//
// let n = 5;
// match n {
//     x if x > 0 => println!("positif {}", x),
//     _ => println!("nilai {}", x),
// }

// === Soal 083 | Tipe 1 | Pattern Match | Sulit ===
// Buat enum `Status { Aktif { level: u8 }, Nonaktif }` dan struct
// `Anggota { nama: String, status: Status }`. Buat array berisi 3 Anggota.
// Iterasi dengan index, lalu match pada referensi status (misal `&anggota.status`):
// Aktif dengan level >= 5 -> cetak "nama: senior level level";
// Aktif dengan level lain -> "nama: reguler";
// Nonaktif -> "nama: nonaktif". Gunakan pola `..` atau `ref` bila diperlukan.

// === Soal 084 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar String hasil salinan dapat dicetak.
//
// let teks = Some(String::from("halo"));
// match &teks {
//     Some(s) => {
//         let milik: String = s;
//         println!("{}", milik);
//     }
//     None => {}
// }

// === Soal 085 | Tipe 1 | Pattern Match | Sulit ===
// Buat array `[10, 20, 30, 40]`. Ambil slice `&arr[..]` lalu match dengan
// pattern slice:
// - slice kosong `[]` -> "kosong"
// - `[x]` -> "satu: x"
// - `[x, y]` -> "dua: x, y"
// - `[pertama, tengah @ .., terakhir]` -> "awal pertama, akhir terakhir, sisa tengah.len()"
// Uji match tersebut untuk slice penuh dan slice `&arr[0..2]`.

// === Soal 086 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar semua panjang slice tertangani.
//
// let arr = [1, 2, 3];
// match &arr[..] {
//     [a, b] => println!("dua: {} {}", a, b),
//     [a, b, ..] => println!("banyak: {} {}", a, b),
// }

// === Soal 087 | Tipe 1 | Pattern Match | Sulit ===
// Buat struct `Info { nama: Option<String>, umur: Option<u8> }`. Buat array
// berisi 3 Info dengan kombinasi Some/None. Untuk setiap info, gunakan match
// pada tuple `(&info.nama, &info.umur)` untuk mencetak:
// - (Some(n), Some(u)) -> "n (u tahun)"
// - (Some(n), None) -> "n (umur tidak diketahui)"
// - (None, Some(u)) -> "tanpa nama (u tahun)"
// - (None, None) -> "data kosong"

// === Soal 088 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar pola alternatif sah dan dapat
// mencetak nilai x.
//
// let n = 5;
// match n {
//     x | x => println!("{}", x),
//     _ => println!("lain"),
// }

// === Soal 089 | Tipe 2 | Pattern Match | Sulit ===
// Perbaiki error kompilasi berikut agar match mencakup semua kemungkinan
// pesan, termasuk angka nol/negatif dan teks pendek.
//
// enum Pesan {
//     Teks(String),
//     Angka(i32),
// }
// let p = Pesan::Teks(String::from("hai"));
// match p {
//     Pesan::Teks(s) if s.len() > 2 => println!("{}", s),
//     Pesan::Teks(_) => println!("pendek"),
//     Pesan::Angka(n) if n > 0 => println!("{}", n),
// }


// === Soal 090 | Tipe 1 | Methods & Associated Functions | Sulit ===
// Buat struct `Antrean { isi: [i32; 5], panjang: usize }`. Buat associated
// function `baru() -> Self` (semua 0, panjang 0). Buat method:
// - `masuk(&mut self, nilai: i32) -> bool`: false jika penuh, true jika berhasil
//   menaruh di indeks panjang lalu menambah panjang
// - `keluar(&mut self) -> Option<i32>`: Some(elemen depan) lalu geser elemen
//   lain ke kiri dan kurangi panjang; None jika kosong
// - `lihat(&self) -> Option<i32>`: Some(elemen depan) tanpa menghapus, None kosong
// Uji: masuk 10, 20, 30; lihat; keluar dua kali; cetak isi dan panjang akhir.

// === Soal 091 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan pengambilan referensi.
//
// struct Data {
//     isi: [i32; 3],
// }
// impl Data {
//     fn awal(&self) -> &i32 {
//         &self.isi[0]
//     }
//     fn ubah(&mut self) {
//         self.isi[0] = 99;
//     }
// }
// let mut d = Data { isi: [1, 2, 3] };
// let r = d.awal();
// d.ubah();
// println!("{}", r);

// === Soal 092 | Tipe 1 | Methods & Associated Functions | Sulit ===
// Buat struct `Bank { saldo: [i64; 2] }` (dua rekening). Buat method:
// - `setor(&mut self, rek: usize, jumlah: i64) -> bool`: false jika rek >= 2
//   atau jumlah <= 0, true jika berhasil
// - `tarik(&mut self, rek: usize, jumlah: i64) -> Option<i64>`: Some(sisa) jika
//   rek valid, jumlah > 0, dan saldo cukup; None selain itu
// - `transfer(&mut self, dari: usize, ke: usize, jumlah: i64) -> bool`: gunakan
//   logika tarik/setor, false jika rek sama atau gagal, true jika berhasil
// Uji pada dua rekening: setor, transfer, tarik gagal, lalu cetak kedua saldo.

// === Soal 093 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut agar objek Mesin bisa dibuat dan dipanaskan.
//
// struct Mesin {
//     suhu: i32,
// }
// impl Mesin {
//     fn nyalakan() -> Self {
//         Mesin { suhu: 0 }
//     }
//     fn panaskan(&mut self) {
//         self.suhu += 10;
//     }
// }
// let m = Mesin::nyalakan;
// let mut m = m;
// m.panaskan();
// println!("{}", m.suhu);

// === Soal 094 | Tipe 1 | Methods & Associated Functions | Sulit ===
// Buat struct `Profil { nama: String, umur: u8, aktif: bool }` dengan pola
// builder: associated function `baru() -> Self` (nama kosong, umur 0, aktif true),
// method `nama(mut self, nama: &str) -> Self`, method `umur(mut self, umur: u8) -> Self`,
// method `nonaktifkan(mut self) -> Self`, dan `cetak(&self)`. Rangkai semuanya
// dalam satu expression: `Profil::baru().nama("Rina").umur(21).nonaktifkan()`,
// lalu panggil cetak pada hasilnya dan cetak juga field aktifnya.

// === Soal 095 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah makna method `cat`.
//
// struct Mobil {
//     warna: String,
//     kecepatan: u32,
// }
// impl Mobil {
//     fn cat(&self, warna: &str) -> Self {
//         Self {
//             warna: self.warna,
//             kecepatan: self.kecepatan,
//         }
//     }
// }
// let m = Mobil { warna: String::from("merah"), kecepatan: 120 };
// let m2 = m.cat("biru");
// println!("{} {}", m2.warna, m2.kecepatan);

// === Soal 096 | Tipe 1 | Methods & Associated Functions | Sulit ===
// Buat enum `Suhu { Celsius(f64), Fahrenheit(f64) }`. Buat associated function
// `dari_kode(kode: char, nilai: f64) -> Option<Self>` ('c'/'C' -> Celsius,
// 'f'/'F' -> Fahrenheit, lainnya None). Buat method `ke_celsius(&self) -> f64`
// dan `ke_fahrenheit(&self) -> f64`. Buat array berisi `Some` hasil dari kode
// 'c' 100.0, 'f' 212.0, dan 'x' 50.0. Iterasi array, pakai if let Some untuk
// menampilkan nilai celsius dan fahrenheit masing-masing suhu.

// === Soal 097 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut agar luas lingkaran dapat dicetak.
//
// enum Bentuk {
//     Lingkaran(f64),
//     Persegi(f64),
// }
// impl Bentuk {
//     fn luas(&self) -> f64 {
//         match self {
//             Bentuk::Lingkaran(r) => 3.14 * r * r,
//             Bentuk::Persegi(s) => s * s,
//         }
//     }
// }
// let b = Bentuk::Lingkaran(7.0);
// let l = b.luas;
// println!("{}", l);

// === Soal 098 | Tipe 1 | Methods & Associated Functions | Sulit ===
// Buat struct `Papan { sel: [char; 9] }`. Buat associated function `baru() -> Self`
// dengan semua sel spasi `' '`. Buat method:
// - `pasang(&mut self, indeks: usize, tanda: char) -> bool`: false jika indeks
//   di luar 0..9 atau sel sudah terisi bukan spasi; true jika berhasil
// - `pemenang(&self) -> Option<char>`: periksa 8 garis kemenangan (3 baris,
//   3 kolom, 2 diagonal) dan kembalikan Some(tanda) jika ketiganya sama dan
//   bukan spasi, selain itu None
// Uji: pasang X di 0, O di 1, X di 3, O di 4, X di 6 -> pemenang harus Some('X');
// coba pasang ulang di indeks 0 -> harus false; cetak pemenang dengan if let.

// === Soal 099 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut agar method `isi_semua` dapat mengisi semua
// sel tanpa konflik peminjaman.
//
// struct Papan {
//     sel: [char; 9],
// }
// impl Papan {
//     fn isi_semua(&mut self, c: char) {
//         let potong: &[char] = &self.sel[..];
//         for i in 0..potong.len() {
//             self.isi_satu(i, c);
//         }
//     }
//     fn isi_satu(&mut self, i: usize, c: char) {
//         self.sel[i] = c;
//     }
// }

// === Soal 100 | Tipe 2 | Methods & Associated Functions | Sulit ===
// Perbaiki error kompilasi berikut tanpa mengubah urutan pemanggilan method.
//
// struct Akun {
//     saldo: i32,
// }
// impl Akun {
//     fn tutup(self) -> i32 {
//         self.saldo
//     }
//     fn saldo(&self) -> i32 {
//         self.saldo
//     }
// }
// let a = Akun { saldo: 100 };
// let s = a.tutup();
// println!("{}", a.saldo());
// println!("{}", s);

fn main() {}
