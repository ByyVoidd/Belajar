fn cetak_angka(data: &[i32]) {
    println!("isi slice: {:?} (panjang: {})", data, data.len());
}

fn main() {
    // 1. Slice dari array
    let arr = [10, 20, 30, 40, 50];
    let tengah = &arr[1..4]; // indeks 1, 2, 3 (indeks 4 tidak ikut)
    let awal = &arr[..2];    // dari awal sampai sebelum indeks 2
    let akhir = &arr[3..];   // dari indeks 3 sampai akhir

    println!("tengah: {:?}", tengah);
    println!("awal: {:?}", awal);
    println!("akhir: {:?}", akhir);

    // 2. Slice dari Vec (array dinamis)
    let vec = vec![100, 200, 300];
    cetak_angka(&vec[..]);
    cetak_angka(tengah);

    // 3. String slice (&str)
    let kalimat = String::from("belajar rust");
    let kata_pertama = &kalimat[0..7];
    let kata_kedua = &kalimat[8..];
    println!("kata 1: {}, kata 2: {}", kata_pertama, kata_kedua);

    // 4. Mutable slice (&mut [i32]) untuk mengubah isi array asli
    let mut nilai = [10, 20, 30, 40];
    let potongan = &mut nilai[1..3];
    potongan[0] = 20;
    potongan[1] = 30;
    println!("nilai setelah diubah: {:?}", nilai);
}