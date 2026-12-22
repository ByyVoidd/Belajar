use crate::Arah::Utara;

/*
================================================================================
LATIHAN STRUKTUR DATA RUST - 100 SOAL
Topik: Slices, Tuples, Structs, Enums, Option, Array, Vectors, HashMap,
       Method, dan if let (plus materi baru: HashSet, BTreeMap, VecDeque, Box,
       Result, derive Hash/Eq, dll. ditandai [materi baru]).

CARA PAKAI:
- Semua soal ada di luar fn main() agar file ini tetap bisa dikompilasi.
- Kerjakan satu per satu: tulis ulang kodenya di dalam fn main() (atau di
  fungsi terpisah) lalu jalankan `cargo run --bin chall10`.
- Tipe soal:
  [T1] = diberi instruksi, tulis sendiri kodenya.
  [T2] = diberi source code yang error, temukan dan perbaiki error-nya
         tanpa mengubah tujuan program, lalu tulis instruksi perbaikannya
         dalam komentar singkat di kodemu.
- Tidak ada kunci jawaban di file ini. Fokus ke logika dan pemahamanmu.
================================================================================

================================================================================
BAGIAN 1: EASY (Soal 1-35)
================================================================================

--- Soal 1 [EASY][T1][Tuples] ---
Buat sebuah tuple bernama `profil` yang berisi nama (String), umur (u8), dan
status aktif (bool). Cetak ketiga nilai tersebut dengan dua cara: akses per
indeks (.0, .1, .2) dan destructuring `let (nama, umur, aktif) = ...`.

--- Soal 2 [EASY][T2][Array] ---
Kode berikut panic saat dijalankan karena indeks di luar batas array:
    let data = [1, 2, 3, 4];
    println!("{}", data[4]);
Perbaiki agar program tetap mencetak elemen TERAKHIR array tanpa panic.
Jangan mengubah isi array.

--- Soal 3 [EASY][T1][Slices] ---
Buat array `[5, 10, 15, 20, 25, 30]`. Ambil slice berisi tiga elemen pertama,
lalu hitung dan cetak jumlah elemen pada slice tersebut. Lakukan juga untuk
tiga elemen terakhir.

--- Soal 4 [EASY][T2][Slices] ---
Perbaiki error kompilasi pada kode berikut, pertahankan perilaku yang diinginkan:
    let mut arr = [10, 20, 30, 40];
    let slice = &arr[0..2];
    arr[0] = 99;
    println!("{:?}", slice);

--- Soal 5 [EASY][T1][Structs] ---
Definisikan struct `Point` dengan field `x: f64` dan `y: f64`. Buat satu
instance, lalu cetakkan koordinatnya dengan format "(%d, %d)" menggunakan
println!. Turunkan (derive) yang diperlukan agar bisa di-print dengan {:?} juga.

--- Soal 6 [EASY][T2][Structs] ---
Kode berikut gagal dikompilasi:
    struct Buku {
        judul: String,
        halaman: u32,
    }
    let b = Buku { judul: String::from("Rust"), pages: 300 };
Perbaiki agar bisa dikompilasi dan nilai halaman tetap 300.

--- Soal 7 [EASY][T1][Enums + if let] ---
Definisikan enum `Arah` dengan varian `Utara`, `Selatan`, `Timur`, `Barat`.
Buat variabel dengan salah satu varian, lalu gunakan `if let` untuk mencetak
"Kamu menuju ke <arah>" hanya jika arahnya `Utara`. Cetak "Bukan utara" untuk
selainnya.

--- Soal 8 [EASY][T1][Option + if let] ---
Buat variabel `nilai: Option<i32>` berisi `Some(85)`. Gunakan `if let Some(x)`
untuk mencetak "Lulus" jika x >= 75, dan "Tidak lulus" jika sebaliknya. Lalu
buat variabel kedua berisi `None` dan cetak "Nilai kosong" dengan if let.

--- Soal 9 [EASY][T2][Option] ---
Perbaiki error kompilasi berikut:
    let value: Option<i32> = Some(5);
    match value {
        Some(n) => println!("{}", n),
    }
Program harus tetap mencetak nilai jika Some dan sesuatu yang wajar jika None.

--- Soal 10 [EASY][T1][Vectors] ---
Buat `Vec<i32>` kosong, lalu: push 10, 20, 30; pop satu elemen dan simpan
hasilnya; cetak isi vektor, panjangnya, dan elemen yang di-pop. Gunakan
`if let` untuk menangani hasil pop.

--- Soal 11 [EASY][T1][HashMap] ---
Buat HashMap `stok` bertipe `HashMap<String, u32>` berisi "apel" -> 10 dan
"jeruk" -> 5. Cetak jumlah stok "apel" menggunakan `if let Some`. Cetak juga
stok "mangga" dan tampilkan "tidak ada" jika key tidak ditemukan.

--- Soal 12 [EASY][T2][HashMap] ---
Perbaiki error kompilasi kode berikut:
    fn main() {
        let mut skor = HashMap::new();
        skor.insert(String::from("Ani"), 90);
        println!("{}", skor["Ani"]);
    }

--- Soal 13 [EASY][T1][Array] ---
Buat array `[2, 4, 6, 8, 10]`. Iterasi dengan `for` untuk mencetak setiap
elemen beserta indeksnya (tanpa menggunakan enumerate jika array, atau boleh
pakai .iter().enumerate() pada array). Cetak juga total jumlahnya.

--- Soal 14 [EASY][T2][Array] ---
Kode ini memiliki kesalahan. Perbaiki:
    let arr = [1, 2, 3];
    let n = arr.len;
    println!("{}", n + 1);

--- Soal 15 [EASY][T1][Tuples] ---
Diberikan `let a = 10; let b = 20;`. Tukar nilai keduanya HANYA dengan teknik
tuple (tanpa variabel temporary ketiga), lalu cetak hasilnya.

--- Soal 16 [EASY][T2][Method] ---
Perbaiki error kompilasi pada struct dan method berikut:
    struct Counter { count: i32 }
    impl Counter {
        fn tambah(&self) {
            self.count += 1;
        }
    }
    fn main() {
        let mut c = Counter { count: 0 };
        c.tambah();
        println!("{}", c.count);
    }

--- Soal 17 [EASY][T1][Structs + Method] ---
Buat struct `Persegi` dengan field `sisi: u32`. Implementasikan method
`luas(&self) -> u32` dan `keliling(&self) -> u32`. Buat satu instance dan
cetak hasil kedua method tersebut.

--- Soal 18 [EASY][T1][Option + if let] ---
Buat fungsi `bagi(a: i32, b: i32) -> Option<i32>` yang mengembalikan `None`
jika b == 0, dan `Some(a / b)` jika b != 0. Panggil dengan (10, 2) dan (10, 0),
lalu tampilkan hasilnya menggunakan `if let Some`.

--- Soal 19 [EASY][T2][if let] ---
Perbaiki error kompilasi berikut:
    let value = 42;
    if let Some(x) = value {
        println!("{}", x);
    }

--- Soal 20 [EASY][T1][Vectors + Tuples] ---
Buat `Vec<(String, i32)>` berisi tiga pasang (nama, umur). Iterasi dengan
`for` dan cetak setiap nama beserta umurnya. Hitung juga rata-rata umur
(cast ke f64 jika perlu).

--- Soal 21 [EASY][T1][HashMap] ---
Buat string "rust itu seru". Hitung frekuensi kemunculan setiap huruf
(mengabaikan spasi) ke dalam `HashMap<char, u32>`, lalu cetak semua isi map.

--- Soal 22 [EASY][T2][HashMap] ---
Perbaiki error kompilasi berikut:
    let mut map = HashMap::new();
    map.insert("a", 10);
    let val = map.get("a");
    println!("{}", val + 5);

--- Soal 23 [EASY][T1][Slices] ---
Buat fungsi `nilai_tertinggi(data: &[i32]) -> Option<i32>` yang mengembalikan
elemen terbesar dari slice, atau None jika slice kosong. Panggil dengan array
dan dengan slice kosong, tampilkan hasilnya dengan if let.

--- Soal 24 [EASY][T2][Structs + &str] ---
Perbaiki error kompilasi/lifetime berikut:
    struct Profil {
        nama: &str,
    }
    fn main() {
        let p = Profil { nama: String::from("Rina") };
        println!("{}", p.nama);
    }

--- Soal 25 [EASY][T1][Enums + if let] ---
Definisikan enum `Pesan` dengan varian `Teks(String)`, `Angka(i32)`, dan
`Berhenti`. Buat variabel berisi `Pesan::Angka(42)`, lalu gunakan `if let`
untuk mencetak angkanya. Buat juga `Pesan::Teks` dan cetak teksnya dengan
`if let` terpisah.

--- Soal 26 [EASY][T2][HashMap + if let] ---
Perbaiki error kompilasi berikut:
    let mut skor: HashMap<String, u32> = HashMap::new();
    skor.insert(String::from("Budi"), 80);
    if let Some(v) = skor.get("Budi") {
        *v += 10;
    }
    println!("{:?}", skor);

--- Soal 27 [EASY][T1][Array] ---
Buat array 2 dimensi `[[1, 2, 3], [4, 5, 6]]`. Cetak setiap elemen dalam
bentuk baris (misal "1 2 3" lalu "4 5 6") menggunakan loop bersarang.

--- Soal 28 [EASY][T2][Vectors] ---
Perbaiki error kompilasi berikut:
    let mut angka = Vec::new();
    angka.push(1);
    angka.push("dua");
    println!("{:?}", angka);

--- Soal 29 [EASY][T1][Tuples] ---
Buat tuple struct `struct Meter(f64);`. Buat instance `Meter(3.5)`, lalu
implementasikan method `ke_cm(&self) -> f64` yang mengembalikan nilai dalam
sentimeter. Panggil dan cetak hasilnya.

--- Soal 30 [EASY][T2][Structs + Tuple] ---
Perbaiki error kompilasi berikut:
    struct Meter(f64);
    fn main() {
        let d = Meter(5.0);
        println!("{}", d[0]);
    }

--- Soal 31 [EASY][T1][Slices + Method] ---
Buat fungsi `jumlah(data: &[i32]) -> i32` yang menjumlahkan semua elemen
slice. Implementasikan juga sebagai method pada struct `Wadah { isi: Vec<i32> }`
bernama `total(&self) -> i32` dengan memanggil fungsi tadi menggunakan slice.

--- Soal 32 [EASY][T2][Slices] ---
Perbaiki error kompilasi berikut:
    fn jumlah(data: [i32]) -> i32 {
        let mut total = 0;
        for x in data { total += x; }
        total
    }
    fn main() {
        let v = [1, 2, 3];
        println!("{}", jumlah(v));
    }

--- Soal 33 [EASY][T1][HashMap] ---
Buat HashMap berisi tiga negara dan ibu kotanya (String -> String). Iterasi
map dengan `for (k, v) in &map` lalu cetak "Ibu kota <k> adalah <v>". Urutan
bebas.

--- Soal 34 [EASY][T1][Option] ---
Buat variabel `x: Option<i32> = Some(7)`. Gunakan `map` untuk mengubahnya
menjadi `Option<i32>` berisi x*2, lalu gunakan `unwrap_or(0)` dan cetak
hasilnya. Lakukan hal sama untuk `None` dan bandingkan hasilnya.

--- Soal 35 [EASY][T2][Option] ---
Perbaiki error kompilasi berikut:
    let maybe = Some(10);
    let hasil = maybe + 5;
    println!("{}", hasil);

================================================================================
BAGIAN 2: MEDIUM (Soal 36-70)
================================================================================

--- Soal 36 [MEDIUM][T1][Structs + Vec + Method] ---
Buat struct `Gudang` dengan field `barang: Vec<String>`. Implementasikan
method `tambah(&mut self, nama: &str)`, `ambil(&mut self) -> Option<String>`
(menghapus dan mengembalikan item terakhir), dan `jumlah(&self) -> usize`.
Uji semua method di main dan tampilkan hasil `ambil` dengan if let.

--- Soal 37 [MEDIUM][T2][Borrowing + Vec] ---
Perbaiki error kompilasi berikut tanpa mengubah logika:
    let mut daftar = vec![1, 2, 3];
    let pertama = &daftar[0];
    daftar.push(4);
    println!("{}", pertama);

--- Soal 38 [MEDIUM][T1][Enums + Method] ---
Definisikan enum `Bentuk` dengan `Lingkaran(f64)`, `Persegi(f64)`, dan
`PersegiPanjang(f64, f64)`. Implementasikan method `luas(&self) -> f64` yang
menghitung luas masing-masing bentuk. Luas lingkaran boleh pakai 3.14.
Buat vector berisi ketiga bentuk, lalu cetak luas tiap bentuk.

--- Soal 39 [MEDIUM][T2][Enums + match] ---
Perbaiki error kompilasi berikut:
    enum Warna { Merah, Hijau, Biru }
    fn nama(w: Warna) -> &'static str {
        match w {
            Warna::Merah => "merah",
            Warna::Hijau => "hijau",
        }
    }

--- Soal 40 [MEDIUM][T1][HashMap + Vec] ---
Buat `HashMap<String, Vec<String>>` untuk mengelompokkan nama berdasarkan
departemen. Isi: "IT" -> ["Ani", "Budi"], "HR" -> ["Citra"]. Lalu tambahkan
"Dedi" ke "IT" dan "Eka" ke departemen baru "Finance". Cetak semua isi map.

--- Soal 41 [MEDIUM][T2][HashMap + Vec] ---
Perbaiki error kompilasi berikut:
    let mut grup: HashMap<String, Vec<String>> = HashMap::new();
    let data = vec![("IT", "Ani"), ("IT", "Budi")];
    for (dept, nama) in data {
        grup.entry(dept).or_insert(Vec::new()).push(nama.to_string());
    }
    println!("{:?}", grup);

--- Soal 42 [MEDIUM][T1][Slices] ---
Buat vector `[3, 8, 1, 9, 4, 7, 2, 6]`. Gunakan method `chunks(3)` pada slice
untuk membagi menjadi kelompok berukuran 3, lalu cetak tiap kelompok dan
jumlah masing-masing kelompok.

--- Soal 43 [MEDIUM][T1][Option] ---
Buat fungsi `huruf_pertama(kata: &str) -> Option<char>` yang mengembalikan
karakter pertama atau None jika kosong. Buat fungsi `awalan_angka(kata: &str)
-> Option<String>` yang memanggil `huruf_pertama` dengan operator `?` dan
mengembalikan Some berisi huruf tersebut dalam bentuk String. Uji dengan "Rust"
dan "".

--- Soal 44 [MEDIUM][T2][Option] ---
Perbaiki error kompilasi berikut:
    fn main() {
        let n: Option<i32> = Some(5);
        let x = n?;
        println!("{}", x);
    }

--- Soal 45 [MEDIUM][T1][Vec + Tuple + Method] ---
Buat struct `Orang { nama: String, umur: u32 }`. Buat vector berisi beberapa
Orang, lalu implementasikan fungsionalitas (method pada struct atau fungsi
biasa) untuk mengurutkan vector berdasarkan umur dari termuda ke tertua.
Cetak hasilnya.

--- Soal 46 [MEDIUM][T2][Vec + Sorting] ---
Perbaiki error kompilasi berikut:
    let mut orang = vec![(String::from("Ani"), 20), (String::from("Budi"), 18)];
    orang.sort_by(|a, b| a.1.cmp(&b.0));
    println!("{:?}", orang);
Program harus tetap mengurutkan berdasarkan umur.

--- Soal 47 [MEDIUM][T1][Structs + Option + Method] ---
Buat struct `Pengguna { nama: String, panggilan: Option<String> }` dan method
`tampilan(&self) -> String` yang mengembalikan `panggilan` jika ada, atau
`nama` jika tidak. Gunakan `if let` di dalam method. Uji dengan dan tanpa
panggilan.

--- Soal 48 [MEDIUM][T2][Option + Ownership] ---
Perbaiki error kompilasi berikut:
    struct User { nama: String, panggilan: Option<String> }
    let u = User {
        nama: String::from("Ani"),
        panggilan: Some(String::from("An")),
    };
    if let Some(n) = u.panggilan {
        println!("{}", n);
    }
    println!("{:?}", u.panggilan);

--- Soal 49 [MEDIUM][T1][Enums + if let] ---
Definisikan enum `Perintah` dengan varian `Tambah(i32)`, `Hapus(i32)`, dan
`Ulang { langkah: u32 }`. Buat variabel berisi `Perintah::Ulang { langkah: 3 }`,
lalu gunakan `if let Perintah::Ulang { langkah }` untuk mencetak nilainya.
Buat juga satu variabel `Perintah::Tambah(5)` dan cetak dengan if let terpisah.

--- Soal 50 [MEDIUM][T2][Enums + if let] ---
Perbaiki error kompilasi berikut:
    enum Event { Klik { x: i32, y: i32 }, Tombol(u8) }
    let e = Event::Klik { x: 5, y: 10 };
    if let Event::Klik(x, y) = e {
        println!("{} {}", x, y);
    }

--- Soal 51 [MEDIUM][T1][HashMap] ---
Buat fungsi `hitung_kata(teks: &str) -> HashMap<String, u32>` yang menghitung
frekuensi setiap kata (dipisah spasi) dalam teks. Panggil dengan
"halo dunia halo rust dunia halo" lalu cetak hasilnya.

--- Soal 52 [MEDIUM][T2][HashMap + Borrowing] ---
Perbaiki error kompilasi berikut:
    let mut map = HashMap::new();
    map.insert("a", 1);
    let v = map.get("a").unwrap();
    map.insert("b", 2);
    println!("{}", v);

--- Soal 53 [MEDIUM][T1][Vec 2D] ---
Buat matriks 3x3 sebagai `Vec<Vec<i32>>` berisi angka 1 sampai 9 baris demi
baris. Buat fungsi `transpose(m: &[Vec<i32>]) -> Vec<Vec<i32>>` yang
menghasilkan matriks transpose-nya. Cetak matriks awal dan hasil transpose.

--- Soal 54 [MEDIUM][T2][Vec 2D] ---
Perbaiki error kompilasi berikut:
    let grid = vec![vec![0; 3]; 3];
    grid[1][1] = 5;
    println!("{:?}", grid);

--- Soal 55 [MEDIUM][T1][Structs + Method] ---
Buat struct `Dompet { saldo: u32 }` dengan method `tambah(&mut self, jumlah:
u32)` dan `kurangi(&mut self, jumlah: u32) -> Option<u32>` yang mengembalikan
sisa saldo jika cukup, atau None jika tidak cukup (saldo tidak berubah).
Uji beberapa transaksi dan tampilkan hasilnya dengan if let.

--- Soal 56 [MEDIUM][T2][Method + Ownership] ---
Perbaiki error kompilasi berikut:
    struct Dompet { saldo: u32 }
    impl Dompet {
        fn pakai(self, jumlah: u32) {
            println!("Sisa {}", self.saldo - jumlah);
        }
    }
    let d = Dompet { saldo: 100 };
    d.pakai(30);
    d.pakai(20);

--- Soal 57 [MEDIUM][T1][Vec + Iterator] ---
Buat vector berisi 1 sampai 10. Gunakan iterator `filter` untuk mengambil
bilangan genap, lalu `map` untuk mengkuadratkannya, dan `sum` untuk
menjumlahkan hasilnya. Cetak totalnya.

--- Soal 58 [MEDIUM][T2][Vec + Iterator] ---
Perbaiki error kompilasi berikut:
    let angka = vec![1, 2, 3, 4, 5];
    let genap: Vec<_> = angka.iter().filter(|x| *x % 2 == 0).map(|x| x * 10).collect();
    println!("{:?}", genap);

--- Soal 59 [MEDIUM][T1][Slices + Option + if let] ---
Buat slice `&[10, 20, 30]`. Ambil elemen indeks ke-1 dengan `.get(1)` dan
cetak isinya dengan `if let Some`. Ambil juga indeks ke-9 dengan `.get(9)`
dan cetak "di luar jangkauan" jika None.

--- Soal 60 [MEDIUM][T2][Option + Pattern] ---
Perbaiki error kompilasi berikut:
    let opt = Some(5);
    if let Some(&x) = opt {
        println!("{}", x);
    }

--- Soal 61 [MEDIUM][T1][Structs + Derive] ---
Buat struct `Nilai { mapel: String, skor: u32 }` dengan derive Debug, Clone,
PartialEq. Buat dua instance yang isinya sama, lalu bandingkan dengan `==`
dan cetak hasilnya. Clone salah satu instance lalu buktikan keduanya sama
dengan `==`.

--- Soal 62 [MEDIUM][T2][Structs + Debug] ---
Perbaiki error kompilasi berikut:
    #[derive(Clone, PartialEq)]
    struct Titik { x: i32, y: i32 }
    fn main() {
        let t = Titik { x: 1, y: 2 };
        println!("{:?}", t);
    }

--- Soal 63 [MEDIUM][T1][Enums + if let] ---
Buat enum `Lampu { Nyala, Mati }`. Buat variabel `lampu = Lampu::Mati`,
ubah nilainya menjadi `Lampu::Nyala` (buat variabel baru atau mut), lalu
gunakan `if let Lampu::Nyala = lampu` untuk mencetak "Lampu menyala",
selain itu "Lampu mati".

--- Soal 64 [MEDIUM][T2][Enums + Reference + if let] ---
Perbaiki error kompilasi berikut:
    enum State { Idle, Running }
    let states = vec![State::Idle, State::Running];
    for s in &states {
        if let State::Running = s {
            println!("running");
        }
    }

--- Soal 65 [MEDIUM][T1][HashMap + Method] ---
Buat HashMap `nilai` berisi 3 siswa dan skornya. Buat fungsi
`tambah_skor(map: &mut HashMap<String, u32>, nama: &str, tambahan: u32)` yang
menambah skor jika nama ada, atau menambahkan entri baru dengan nilai
`tambahan` jika belum ada. Uji pada nama yang ada dan yang belum ada.

--- Soal 66 [MEDIUM][T2][HashMap + Borrowing] ---
Perbaiki error kompilasi berikut:
    let mut map = HashMap::new();
    map.insert("a", 1);
    let v = map.get_mut("a").unwrap();
    map.insert("b", 2);
    *v += 1;
    println!("{:?}", map);

--- Soal 67 [MEDIUM][T1][Tuples + Function] ---
Buat fungsi `statistik(data: &[i32]) -> (i32, i32, f64)` yang mengembalikan
(nilai minimum, nilai maksimum, rata-rata). Untuk slice kosong kembalikan
(0, 0, 0.0). Uji dengan `[4, 8, 1, 9]` dan slice kosong, cetak hasilnya.

--- Soal 68 [MEDIUM][T2][Tuples] ---
Perbaiki error kompilasi berikut:
    let (a, b) = (10, 20, 30);
    println!("{} {}", a, b);

--- Soal 69 [MEDIUM][T1][Slices] ---
Buat fungsi `pasangan_terbesar(data: &[i32]) -> Option<(i32, i32)>` yang
menggunakan `.windows(2)` untuk mencari dua elemen bersebelahan dengan jumlah
terbesar. Kembalikan None jika slice kurang dari 2 elemen. Uji fungsinya.

--- Soal 70 [MEDIUM][T2][Slices + Borrowing] ---
Perbaiki error kompilasi berikut:
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{}", first);

================================================================================
BAGIAN 3: HARD (Soal 71-95)
================================================================================

--- Soal 71 [HARD][T1][HashMap + Vec + Tuple] ---
Buat struktur data nilai mahasiswa:
`HashMap<String, Vec<(String, u32)>>` dengan key nama mahasiswa dan value
daftar (nama mata kuliah, skor). Isi data untuk 2 mahasiswa dengan masing-masing
3 mata kuliah. Buat fungsi `rata_rata(map: &HashMap<String, Vec<(String, u32)>>,
nama: &str) -> Option<f64>` yang menghitung rata-rata skor mahasiswa tersebut,
mengembalikan None jika mahasiswa tidak ada. Cetak rata-rata semua mahasiswa.

--- Soal 72 [HARD][T2][HashMap + Borrowing] ---
Perbaiki error kompilasi berikut:
    let mut db: HashMap<String, HashMap<String, i32>> = HashMap::new();
    db.insert(String::from("A"), HashMap::new());
    let inner = db.get("A").unwrap();
    inner.insert(String::from("x"), 1);
    println!("{:?}", db);

--- Soal 73 [HARD][T1][Enums + Box - materi baru: Box] ---
[materi baru: Box untuk rekursi ukuran tak terbatas]
Definisikan enum `Ekspresi` dengan varian:
- `Angka(f64)`
- `Tambah(Box<Ekspresi>, Box<Ekspresi>)`
- `Kali(Box<Ekspresi>, Box<Ekspresi>)`
Buat fungsi `evaluasi(e: &Ekspresi) -> f64` yang menghitung nilai ekspresi
menggunakan match. Uji dengan (2 + 3) * 4 dan cetak hasilnya.

--- Soal 74 [HARD][T2][Enums + Box] ---
Perbaiki error kompilasi berikut:
    enum List {
        Nil,
        Cons(i32, List),
    }
Program harus tetap berupa linked list rekursif yang bisa dikompilasi.

--- Soal 75 [HARD][T1][materi baru: HashSet] ---
[materi baru: HashSet untuk data unik]
Buat vector `[1, 2, 2, 3, 4, 4, 5, 1]`. Masukkan ke dalam `HashSet<i32>`, lalu
ubah kembali menjadi `Vec<i32>`. Cetak isi HashSet (jumlah unik) dan vector
hasilnya. Jelaskan dalam komentar singkat mengapa urutan vector hasil bisa
berbeda dari aslinya.

--- Soal 76 [HARD][T2][materi baru: HashSet] ---
Perbaiki error kompilasi berikut:
    let mut unik = HashSet::new();
    unik.insert(1);
    unik.insert(2);
    unik.insert(1);
    println!("{:?}", unik);

--- Soal 77 [HARD][T1][materi baru: BTreeMap] ---
[materi baru: BTreeMap menyimpan key terurut]
Buat `BTreeMap<String, i32>` berisi nilai ujian ("Rina" -> 80, "Andi" -> 90,
"Budi" -> 70). Iterasi dan cetak dalam urutan key. Bandingkan dengan
HashMap di komentar: struktur mana yang menjamin urutan key terurut?

--- Soal 78 [HARD][T2][materi baru: BTreeMap] ---
Perbaiki error kompilasi berikut:
    let mut peringkat = BTreeMap::new();
    peringkat.insert(3, "Citra");
    peringkat.insert(1, "Ani");
    peringkat.insert(2, "Budi");
    for (k, v) in &peringkat {
        println!("{}: {}", k, v);
    }

--- Soal 79 [HARD][T1][Structs + Vec + Iterator] ---
Buat struct `Produk { nama: String, harga: u32, stok: u32 }`. Buat vector
berisi 4 produk. Implementasikan method pada struct `Katalog { produk:
Vec<Produk> }`:
- `total_nilai(&self) -> u32` (jumlah harga * stok semua produk)
- `cari(&self, nama: &str) -> Option<&Produk>` (gunakan iter().find())
- `stok_habis(&self) -> Vec<&Produk>` (filter stok == 0)
Uji ketiganya di main.

--- Soal 80 [HARD][T2][Lifetime / Borrowing] ---
Perbaiki error kompilasi berikut:
    fn default_name() -> &str {
        let s = String::from("tanpa nama");
        &s
    }
    fn main() {
        println!("{}", default_name());
    }

--- Soal 81 [HARD][T1][materi baru: VecDeque] ---
[materi baru: VecDeque untuk antrean di kedua ujung]
Buat `VecDeque<i32>`. Push 1, 2, 3 ke belakang; push 0 ke depan; push 4 ke
belakang. Lalu pop dari depan dan belakang masing-masing satu kali, tampilkan
hasilnya dengan `if let Some`. Buat fungsi kecil `putar(k: usize, q: &mut
VecDeque<i32>)` yang memindahkan elemen depan ke belakang sebanyak k kali
(menggunakan pop_front dan push_back). Uji dengan [1, 2, 3, 4, 5], k=2.

--- Soal 82 [HARD][T2][materi baru: VecDeque] ---
Perbaiki error kompilasi berikut:
    let mut antrean = VecDeque::new();
    antrean.push_back(10);
    antrean.push_back(20);
    let depan = antrean.pop_front();
    println!("{}", depan + 5);

--- Soal 83 [HARD][T1][materi baru: derive Hash, Eq] ---
[materi baru: struct sebagai key HashMap butuh Hash + Eq]
Buat struct `KodeBarang { kode: String }`. Turunkan trait yang dibutuhkan agar
bisa dipakai sebagai key `HashMap<KodeBarang, u32>`. Isi 2 barang dengan stok
berbeda, lalu cetak stok berdasarkan key yang dicari. Jelaskan di komentar
trait apa saja yang wajib diturunkan.

--- Soal 84 [HARD][T2][materi baru: HashMap key trait] ---
Perbaiki error kompilasi berikut:
    #[derive(PartialEq, Eq)]
    struct Kode(i32);
    fn main() {
        let mut map = HashMap::new();
        map.insert(Kode(1), "satu");
        println!("{:?}", map);
    }

--- Soal 85 [HARD][T1][Slices + Vec] ---
Buat vector `[5, 2, 9, 1, 5, 6, 2]`. Urutkan bagian `v[2..5]` saja secara
menurun menggunakan method `sort_by` pada slice (perlu mutable slice), lalu
hapus elemen duplikat berurutan dengan `dedup` pada vector (setelah sort
whole vector). Cetak hasil antara dan akhir.

--- Soal 86 [HARD][T2][Slices + Sorting] ---
Perbaiki error kompilasi berikut:
    let mut vals = vec![3, 1, 2];
    let slice = &vals[..];
    slice.sort();
    vals.push(4);
    println!("{:?}", vals);

--- Soal 87 [HARD][T1][Option bertingkat] ---
Buat fungsi `cari_koordinat(data: &[Option<Option<i32>>], idx: usize) ->
Option<i32>` yang mengembalikan:
- None jika idx di luar panjang slice
- None jika elemennya None atau Some(None)
- nilai i32 jika Some(Some(x))
Gunakan `if let Some(Some(x))` dan/atau `.get(idx)`. Uji dengan slice berisi
`[Some(Some(7)), Some(None), None]` untuk idx 0, 1, 2, dan 5.

--- Soal 88 [HARD][T2][Option bertingkat] ---
Perbaiki error kompilasi berikut:
    let nested: Option<Option<i32>> = Some(Some(7));
    if let Some(x) = nested {
        println!("{}", x + 1);
    }

--- Soal 89 [HARD][T1][materi baru: Result + Option] ---
[materi baru: Result<T, E> dan konversi ke Option]
Buat fungsi `ke_angka(teks: &str) -> Result<i32, String>` yang mem-parse teks
menjadi i32; jika gagal kembalikan `Err` berisi pesan. Buat fungsi
`jumlah_teks(daftar: &[&str]) -> Option<i32>` yang mengubah tiap elemen dengan
`ke_angka(...).ok()?` lalu menjumlahkannya. Uji dengan ["10", "20", "30"] dan
["10", "abc", "30"], tampilkan hasil dengan if let.

--- Soal 90 [HARD][T2][materi baru: Result + Option] ---
Perbaiki error kompilasi berikut:
    fn parse(teks: &str) -> Result<i32, String> {
        let n: Option<i32> = teks.parse().ok();
        let nilai = n?;
        Ok(nilai)
    }

--- Soal 91 [HARD][T1][HashMap + Vec (graf)] ---
Buat graf sederhana sebagai `HashMap<i32, Vec<i32>>` dengan node 1..=5
(misalnya 1 terhubung ke 2 dan 3, 2 ke 4, 3 ke 5). Buat fungsi `bfs(graf:
&HashMap<i32, Vec<i32>>, mulai: i32) -> Vec<i32>` yang menelusuri graf
menggunakan antrean (boleh VecDeque atau Vec) dan menandai node yang sudah
dikunjungi (gunakan HashSet). Kembalikan urutan kunjungan. Uji dari node 1.

--- Soal 92 [HARD][T2][HashMap + Borrowing di loop] ---
Perbaiki error kompilasi berikut:
    let mut graf: HashMap<i32, Vec<i32>> = HashMap::new();
    graf.insert(1, vec![2, 3]);
    graf.insert(2, vec![4]);
    let mut stack = vec![1];
    while let Some(node) = stack.pop() {
        for next in graf[&node] {
            stack.push(next);
        }
    }

--- Soal 93 [HARD][T1][Enums + Vec + Method] ---
Buat enum `Perintah` dengan varian `Push(i32)`, `Pop`, `Add(i32)`, `Clear`.
Buat struct `Mesin { stack: Vec<i32> }` dengan method `jalankan(&mut self,
p: Perintah)` yang memakai match:
- Push(n): tambahkan n ke stack
- Pop: hapus elemen terakhir (jika ada, pakai if let atau pop)
- Add(n): tambahkan n ke SEMUA elemen stack
- Clear: kosongkan stack
Buat vector perintah `[Push(1), Push(2), Add(10), Pop, Push(5)]`, jalankan
semuanya secara berurutan, lalu cetak isi stack akhir.

--- Soal 94 [HARD][T2][Enums + if let] ---
Perbaiki error kompilasi berikut:
    enum Aksi { Tambah(i32), Hapus(i32), Bersihkan }
    fn jalankan(aksi: Aksi, data: &mut Vec<i32>) {
        if let Aksi::Tambah(n) = aksi {
            data.push(n);
        } else if let Aksi::Hapus(n) = aksi {
            data.retain(|x| x != n);
        } else if let Aksi::Bersihkan = aksi {
            data.clear();
        }
    }

--- Soal 95 [HARD][T2][Iterator + Closure] ---
Perbaiki error kompilasi berikut:
    let mut angka = vec![1, 2, 3, 4, 5, 6];
    angka.retain(|x| x * 2 > 5);
    println!("{:?}", angka);

================================================================================
BAGIAN 4: PROYEK KECIL (Soal 96-100)
================================================================================

--- Soal 96 [PROYEK][T1][Enums + Option + if let + Method] ---
PROYEK: KALKULATOR SEDERHANA
Buat program kalkulator tanpa input pengguna (data di-hardcode dulu), dengan
ketentuan:
1. Enum `Operator` berisi `Tambah`, `Kurang`, `Kali`, `Bagi`.
2. Struct `Operasi { a: f64, b: f64, op: Operator }`.
3. Method `hitung(&self) -> Option<f64>` pada struct tersebut:
   - Tambah/Kurang/Kali mengembalikan Some(hasil)
   - Bagi mengembalikan None jika b == 0.0, selain itu Some(a / b)
   Gunakan match pada `self.op`.
4. Di main, buat vector berisi minimal 5 Operasi (termasuk pembagian dengan
   pembagi 0). Iterasi, panggil hitung(), dan tampilkan hasilnya menggunakan
   `if let Some(hasil)` (cetak "Hasil: ...") dan `else` (cetak "Error: pembagi
   nol"). Tambahkan juga format dua angka di belakang koma dengan {:.2}.

--- Soal 97 [PROYEK][T1][Structs + HashMap + Vec + Option + Method] ---
PROYEK: MESIN KASIR
Buat simulasi mesin kasir dengan ketentuan:
1. Struct `Barang { nama: String, harga: u32 }`.
2. Enum `MetodeBayar { Tunai, Kartu, Qris }`.
3. Struct `Keranjang { isi: Vec<(Barang, u32)> }` (barang dan jumlah beli)
   dengan method:
   - `tambah(&mut self, barang: Barang, jumlah: u32)`
   - `total(&self) -> u32` (jumlahkan harga * jumlah)
   - `cari(&self, nama: &str) -> Option<u32>` (kembalikan jumlah beli barang
     tersebut, atau None jika tidak ada di keranjang)
4. Buat `HashMap<String, u32>` harga_barang berisi 4 barang (harga sebagai
   sumber data). Buat vector barang yang akan dibeli (nama, jumlah).
5. Iterasi daftar belanja: cari harga di HashMap dengan if let Some; jika
   ditemukan buat Barang dan tambah ke keranjang; jika tidak, cetak "Barang
   tidak ditemukan: <nama>".
6. Hitung total, beri diskon 10% jika total > 100000 (gunakan if), lalu
   tampilkan total akhir dan metode pembayaran (buat satu variabel enum dan
   cetak namanya dengan match). Tampilkan juga jumlah salah satu barang
   dengan method `cari` memakai if let.

--- Soal 98 [PROYEK][T1][Structs + Vec + Slice + Option + Enums + if let] ---
PROYEK: BUKU NILAI MAHASISWA
Buat program pengelola nilai dengan ketentuan:
1. Enum `Grade { A, B, C, D, E }` dan method `dari_skor(skor: u32) -> Grade`
   (>=85 A, >=75 B, >=60 C, >=50 D, selain itu E) memakai if/else, serta
   method `label(&self) -> &'static str` memakai match.
2. Struct `Mahasiswa { nama: String, skor: Vec<u32> }`.
3. Struct `Kelas { daftar: Vec<Mahasiswa> }` dengan method:
   - `tambah(&mut self, m: Mahasiswa)`
   - `rata_rata(&self, nama: &str) -> Option<f64>` (cari mahasiswa dengan
     iter().find(), hitung rata-rata dari slice skor; untuk skor kosong
     kembalikan Some(0.0))
   - `terbaik(&self) -> Option<&Mahasiswa>` (mahasiswa dengan rata-rata
     tertinggi, None jika kelas kosong)
4. Isi kelas dengan minimal 3 mahasiswa (salah satunya skor kosong).
5. Iterasi semua mahasiswa, hitung rata-rata masing-masing, konversi ke Grade
   dengan `Grade::dari_skor(rata as u32)`, lalu cetak nama, rata-rata ({:.1}),
   dan label grade.
6. Cari rata-rata satu mahasiswa yang tidak terdaftar; tampilkan "tidak
   ditemukan" jika None. Tampilkan mahasiswa terbaik dengan if let.
7. Hitung rata-rata SELURUH kelas menggunakan fungsi yang menerima `&[Mahasiswa]`
   (latihan slices).

--- Soal 99 [PROYEK][T2][Structs + HashMap + Vec + Option + Method] ---
PROYEK: PERBAIKI MANAJEMEN INVENTARIS (banyak error)
Kode proyek berikut memiliki beberapa error kompilasi/logika. Perbaiki semuanya
sehingga program berjalan sesuai perilaku yang dijelaskan di komentar kode.
Jangan mengganti struktur data yang diminta.

    use std::collections::HashMap;

    struct Item {
        nama: String,
        harga: u32,
        stok: u32,
    }

    struct Inventaris {
        data: HashMap<String, Item>,
    }

    impl Inventaris {
        fn new() -> Self {
            Inventaris { data: HashMap::new() }
        }

        fn tambah(&self, nama: &str, harga: u32, stok: u32) {
            let item = Item {
                nama: nama.to_string(),
                harga,
                stok,
            };
            self.data.insert(nama.to_string(), item);
        }

        fn ambil(&mut self, nama: &str, jumlah: u32) -> Option<u32> {
            let item = self.data.get(nama);
            if let Some(it) = item {
                if it.stok >= jumlah {
                    it.stok -= jumlah;
                    return Some(it.stok);
                }
            }
            None
        }

        fn total_nilai(&self) -> u32 {
            let mut total = 0;
            for (_, item) in self.data {
                total += item.harga * item.stok;
            }
            total
        }

        fn stok_rendah(&self, batas: u32) -> Vec<&Item> {
            self.data
                .values()
                .filter(|it| it.stok < batas)
                .collect()
        }
    }

    fn main() {
        let mut inv = Inventaris::new();
        inv.tambah("pensil", 2000, 10);
        inv.tambah("buku", 5000, 3);
        inv.tambah("penghapus", 1500, 0);

        // Harus berhasil: sisa stok pensil 7
        if let Some(sisa) = inv.ambil("pensil", 3) {
            println!("Sisa pensil: {}", sisa);
        }

        // Harus gagal (None) karena stok buku cuma 3, minta 5
        if let Some(sisa) = inv.ambil("buku", 5) {
            println!("Sisa buku: {}", sisa);
        } else {
            println!("Stok buku tidak cukup");
        }

        // Harus mencetak total nilai seluruh inventaris
        println!("Total nilai: {}", inv.total_nilai());

        // Barang dengan stok di bawah 5: buku dan penghapus
        let rendah = inv.stok_rendah(5);
        println!("Jumlah stok rendah: {}", rendah.len());
        for it in rendah {
            println!("- {} (stok {})", it.nama, it.stok);
        }
    }

Petunjuk: periksa setiap method (mutabilitas, kepemilikan/borrow, dan method
HashMap yang tepat). Tulis daftar error yang kamu temukan di komentar kodemu
sebelum memperbaikinya.

--- Soal 100 [PROYEK][T1][HashMap + Option + Enums + Vec + Method + if let] ---
PROYEK: SISTEM PEMINJAMAN PERPUSTAKAAN
Buat program perpustakaan sederhana dengan ketentuan:
1. Struct `Buku { judul: String, penulis: String }`.
2. Enum `Status { Tersedia, Dipinjam { oleh: String, hari: u32 } }`.
3. Gunakan `HashMap<String, (Buku, Status)>` dengan key judul buku.
4. Buat struct `Perpustakaan { koleksi: HashMap<String, (Buku, Status)> }`
   dengan method:
   - `tambah_buku(&mut self, buku: Buku)`
   - `pinjam(&mut self, judul: &str, peminjam: &str, hari: u32) -> Result<(),
     String>`: Ok(()) jika buku ada dan status Tersedia (ubah status jadi
     Dipinjam); Err("buku tidak ditemukan") jika judul tidak ada;
     Err("buku sedang dipinjam") jika sudah Dipinjam. (materi baru: Result<T,E>)
   - `kembalikan(&mut self, judul: &str) -> Option<u32>`: jika status
     Dipinjam, ubah kembali ke Tersedia dan kembalikan Some(hari); jika tidak
     ada atau Tersedia, kembalikan None.
   - `daftar_tersedia(&self) -> Vec<&Buku>`: kumpulkan buku berstatus Tersedia.
5. Di main: tambahkan 3 buku; lakukan peminjaman (1 sukses, 1 buku tidak ada,
   1 buku yang sudah dipinjam); tampilkan pesan dengan match pada Result
   (Ok -> "Peminjaman berhasil", Err(msg) -> "Gagal: {msg}"). Lakukan
   pengembalian satu buku dan tampilkan lama pinjam menggunakan `if let Some`.
6. Iterasi koleksi untuk mencetak status tiap buku. Untuk status Dipinjam
   gunakan `if let Status::Dipinjam { oleh, hari } = ...` (perhatikan
   referensi) dan cetak peminjam serta harinya. Tampilkan daftar buku tersedia.

================================================================================
SELESAI - 100 SOAL. Selamat berlatih!
================================================================================
*/
   
    #[derive(Debug)]
    struct Point {
        x: f64,
        y: f64,
    }

    #[derive(Debug)]
    struct Buku {
        judul: String,
        halaman: u32,
    }

    #[derive(Debug)]
    enum Arah {
        Utara,
        Selatan,
        Timur,
        Barat,
    }

fn main() {
      use std::collections::HashMap;

    // Soal 1 
    let profil = (String::from("Amelia"), 16, true);
    println!("Nama: {}", profil.0);
    println!("Umur: {}", profil.1);
    println!("Status aktif: {}", profil.2);

    let (nama, umur, aktif) = profil;
    println!("Nama: {}, Umur: {}, Aktif: {}", nama, umur, aktif);

    // Soal 2 
    let data = [1, 2, 3, 4];
    println!("{}", data[data.len() -1]);

    // Soal 3 
    let array = [5, 10, 15, 20, 25, 30];
    println!("jumlah elemen pertamanya adalah: {}", array[..3].len());
    println!("jumlah elemen terakhir adalah: {}", array[3..].len());

    // Soal 4 
    let mut arr = [10, 20, 30, 40];
    let slice = &arr[0..2];
    println!("{:?}", slice);

    arr[0] = 99;

    // Soal 5 
    let data = Point {
        x: 6.7,
        y: 8.7,
    };

    println!("{}, {}", data.x, data.y);
    println!("{:?}", data);

    // Soal 6 
    let b = Buku { 
        judul: String::from("Rust"),
        halaman: 300, 
    };

    println!("{:?}", b);

    // Soal 7
    let arahku = Arah::Utara;

    if let Arah @ Arah::Utara = arahku {
        println!("Kamu menuju ke arah utara");
    } else {
        println!("Bukan Utara");
    }

    // Soal 8 
    let nilai: Option<i32> = Some(85);

    if let Some(x) = nilai{
        if x >= 75 {
             println!("Lulus");
        } else {
        println!("Tidak lulus");
        }
    } else {
        println!("Nilai kosong");
    }

    let my_var: Option<i32> = None;
    
    if let Some(x) = my_var {
        println!("{}", x);
    } else {
        println!("Nilai kosong");
    }

    // Soal 9 
    let value: Option<i32> = Some(5);
    match value {
        Some(n) => println!("{}", n),
        None => println!("Nothing at this position"),
    }

    // Soal 10 
    let mut my_Var: Vec<i32> = Vec::new();
    
    my_Var.push(10);
    my_Var.push(20);
    my_Var.push(30);

    let ambil_elemen = my_Var.pop();

    if let Some(nilai) = ambil_elemen {
        println!("Elemen being popped: {}", nilai);
    } else {
        println!("No elemen was being popped.");
    }

    println!("Isi vektor: {:?}", my_Var);
    println!("Panjang vektor: {}", my_Var.len());

    // Soal 11
    let mut stok: HashMap<String, u32> = HashMap::new();
    stok.insert("jeruk".to_string(), 10);
    stok.insert("mangga".to_string(), 5);

    if let Some(jumlah) = stok.get("jeruk") {
        println!("Jumlah stok apel adalah {}", jumlah);
    }
    
    if let Some(jumlah_m) = stok.get("mangga")  {
        println!("Jumlah stok mangga adalah {}", jumlah_m);
    } else {
        println!("tidak ada");
    }

    // Soal 12 
    let mut skor = HashMap::new();
    skor.insert(("Ani").to_string(), 90);
    println!("{}", skor["Ani"]);

    // Soal 13
    Buat array `[2, 4, 6, 8, 10]`. Iterasi dengan `for` untuk mencetak setiap
    elemen beserta indeksnya (tanpa menggunakan enumerate jika array, atau boleh
    pakai .iter().enumerate() pada array). Cetak juga total jumlahnya.
    
    /*

--- Soal 14 [EASY][T2][Array] ---
Kode ini memiliki kesalahan. Perbaiki:
    let arr = [1, 2, 3];
    let n = arr.len;
    println!("{}", n + 1);

--- Soal 15 [EASY][T1][Tuples] ---
Diberikan `let a = 10; let b = 20;`. Tukar nilai keduanya HANYA dengan teknik
tuple (tanpa variabel temporary ketiga), lalu cetak hasilnya.

--- Soal 16 [EASY][T2][Method] ---
Perbaiki error kompilasi pada struct dan method berikut:
    struct Counter { count: i32 }
    impl Counter {
        fn tambah(&self) {
            self.count += 1;
        }
    }
    fn main() {
        let mut c = Counter { count: 0 };
        c.tambah();
        println!("{}", c.count);
    }

--- Soal 17 [EASY][T1][Structs + Method] ---
Buat struct `Persegi` dengan field `sisi: u32`. Implementasikan method
`luas(&self) -> u32` dan `keliling(&self) -> u32`. Buat satu instance dan
cetak hasil kedua method tersebut.

--- Soal 18 [EASY][T1][Option + if let] ---
Buat fungsi `bagi(a: i32, b: i32) -> Option<i32>` yang mengembalikan `None`
jika b == 0, dan `Some(a / b)` jika b != 0. Panggil dengan (10, 2) dan (10, 0),
lalu tampilkan hasilnya menggunakan `if let Some`.

--- Soal 19 [EASY][T2][if let] ---
Perbaiki error kompilasi berikut:
    let value = 42;
    if let Some(x) = value {
        println!("{}", x);
    }

--- Soal 20 [EASY][T1][Vectors + Tuples] ---
Buat `Vec<(String, i32)>` berisi tiga pasang (nama, umur). Iterasi dengan
`for` dan cetak setiap nama beserta umurnya. Hitung juga rata-rata umur
(cast ke f64 jika perlu).
    */
}
