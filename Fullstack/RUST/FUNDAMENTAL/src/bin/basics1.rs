fn main() {
    // {} adalah sebuah placeholder dalam RUST.
    let nama = "Amelia";
    let usia = 16; 
    println!("Halo, saya {}, berusia {}.", nama, usia);

    let mut x = 5;
    println!("Before: {}", x);
    x = 10;
    println!("After: {}", x);

    // Berbagai tipe data dalam RUST.
    let my_num = 5;
    let my_age = -5;
    let my_number: u32 = 67;
    let my_double = 5.99;
    let my_letter = "A";
    let my_bool = false;
    let my_text = "AMELIA";

    // CONST, berbeda dengan variabel, dimnana berisi data yang ridak pernah berubah.
    const ulang_tahun: i32 = 2010;
    const MINUTES_PER_HOUR: i32 = 60;

    // CASTING: Mengganti sebuah value satu ke yang lain.
    // Number -> Double
    let total: i32 = 7;
    let count: i32 = 2;

    println!("Without casting: {}", total % count);

    let average = total as f64;
    println!("With casting: {}", average);

    // Double -> Number
    let price: f64 = 9.99;
    let whole = price as i32;
    println!("{}", whole);

    // Text -> Number
    let text = "2";
    let number: i32 = text.parse().unwrap();
    println!("{}", number + 8);

    let year = 2026;
    let text = year.to_string();
    println!("{} has {} digits", text, text.len());

}