use std::fs::read_to_string;

fn main() {
    // STRINGS dalam bahasa RUST.
    let greeting: &str = "Hello";
    println!("{}", greeting);

    /*
    Ada dua tipe string dalam RUST.
    1. &str = string slice, digunakan untuk fixed text.
    2. String = digunakan untuk text yang dapat diubah/berubah
    */

    // Membuat STRING, ada dua cara.
    let text1 = "Amelia".to_string();
    let text2 = String::from("Amelia");

    // Mengganti/mengubah STRING, ada dua cara.
    let mut text3 = String::from("AkuGay, ");
    text3.push_str("Hihu");
    println!("{}", text3); // AkuGay, Hihu
    
    let mut text4 = String::from("Ameli");
    text4.push('a');
    println!("{}", text4); // Amelia
    /*
    push_str() = untuk menambahkan kalimat.
    push() = Untuk menambahkan huruf.
    */

    // CONCATENATE STRINGS, ada dua cara.
    let s1 = String::from("Hello");
    let s2 = String::from("World!");
    let s3 = String::from("What a beautiful day!");
    let result = format!("{} {} {}", s1, s2, s3);
    println!("{}", result);
        
    let s4 = String::from("Hello");
    let s5 = String::from("World!");
    let s6 = String::from("What a beautiful day!");
    let result = s4 + " " + &s5 + " " + &s6;
    println!("{}", result);

    // STRING LENGTH, jumlah huruf dalam string(len()).
    let name = String::from("John");
    println!("Length: {}", name.len()); // 4

    // Metode modifikasi STRING dalam RUST.

    // uppercase(KAPITAL) & lowercase(NON-kapital)
    let text = String::from("Hello World");
    println!("{}", text.to_uppercase());
    println!("{}", text.to_lowercase());

    // Menghilangkan Spasi(trim()).
    let name = " Liam ";
    println!("[{}]", name);
    println!("[{}]", name.trim());

    // Mencari sebuah kata dalam STRING.
    let text = String::from("I love Rust");
    println!("{}", text.contains("Rust")); // True
    println!("{}", text.starts_with("I")); // True
    println!("{}", text.ends_with("Python")); // False

    /*
    contains() = mengecek apakah ada text didalamnya.
    starts_with() = mengecek awalan/kalimat depan.
    ends_with() = mengecek akhiran/kalimat belakang.
    */

    // Mengganti text dalam STRING(replace()).
    let text = String::from("I like cats");
    let new_text = text.replace("cats", "dogs");
    println!("{}", new_text);

    // Ukuran bytes dan karakter(chars().count()).
    let word = "Café";
    println!("{}", word.len());
    println!("{}", word.chars().count());

    // LOOP dengan karakter
    let name = "John";
    for c in name.chars() {
        println!("{}", c);
    }

    // Memotong STRING(split()).
    let fruits = "apple,banana,cherry";
    for fruit in fruits.split(",") {
        println!("{}", fruit);
    }
}