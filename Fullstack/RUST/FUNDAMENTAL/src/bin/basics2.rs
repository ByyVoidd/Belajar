fn main() {
    // OPERATOR dalam bahasa RUST

    // OPERASI ARITMATIKA
    let add = 5 + 3;
    let sub = 10 - 4;
    let mul = 6 * 2;
    let div = 12 / 3;
    let rem = 10 % 3;

    println!("Add: {}", add);
    println!("Sub: {}", sub);
    println!("Mul: {}", mul);
    println!("Div: {}", div);
    println!("Rem: {}", rem);

    // OPERASI ASSIGNMENT
    let mut x = 10;
    println!("Start: {}", x);

    x += 5;
    println!("After += 5: {}", x);

    x -= 2;
    println!("After -= 2: {}", x);

    x *= 2;
    println!("After *= 2: {}", x);

    x /= 3;
    println!("After /= 3: {}", x);

    x %= 4;
    println!("After %= 4: {}", x);

    // OPERASI PERBANDINGAN
    let a = 5;
    let b = 10;

    println!("5 == 10: {}", a == b);
    println!("5 != 10: {}", a != b);
    println!("5 < 10: {}", a < b);
    println!("5 >= 10: {}", a >= b);

    // OPERASI LOGIKA
    let logged_in = true;
    let is_admin = false;

    println!("Is regular user: {}", logged_in && !is_admin);
    println!("Has any access: {}", logged_in || is_admin);
    println!("Not logged in: {}", !logged_in);

    // MATEMATIKA dalam bahasa RUST

    // Menentukan nilai minimal dan maksimal
    let angka1 = 5;
    let angka2 = 10;

    println!("{}", a.max(b)); // 10
    println!("{}", a.min(b)); // 5

    // Menentukan nilai/angka absolut
    let temperature: i32 = -7;
    println!("{}", temperature.abs());

    // Menentukan akar kuadrat suatu nilai
    let square = 25;
    println!("{}", (square as f64).sqrt());

    // 


}