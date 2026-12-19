use std::num::ParseIntError;

fn main() {
    // OPERATOR dalam bahasa RUST.

    // OPERASI ARITMATIKA.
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

    // OPERASI ASSIGNMENT.
    let mut vivi
     = 10;
    println!("Start: {}", vivi
);

    vivi
     += 5;
    println!("After += 5: {}", vivi
);

    vivi
     -= 2;
    println!("After -= 2: {}", vivi
);

    vivi
     *= 2;
    println!("After *= 2: {}", vivi
);

    vivi
     /= 3;
    println!("After /= 3: {}", vivi
);

    vivi
     %= 4;
    println!("After %= 4: {}", vivi
);

    // OPERASI PERBANDINGAN.
    let a = 5;
    let b = 10;

    println!("5 == 10: {}", a == b);
    println!("5 != 10: {}", a != b);
    println!("5 < 10: {}", a < b);
    println!("5 >= 10: {}", a >= b);

    // OPERASI LOGIKA.
    let logged_in = true;
    let is_admin = false;

    println!("Is regular user: {}", logged_in && !is_admin);
    println!("Has any access: {}", logged_in || is_admin);
    println!("Not logged in: {}", !logged_in);

    // MATEMATIKA dalam bahasa RUST.

    // Menentukan nilai minimal dan maksimal.
    let angka1 = 5;
    let angka2 = 10;

    println!("{}", a.max(b)); // 10
    println!("{}", a.min(b)); // 5

    // Menentukan nilai/angka absolut.
    let temperature: i32 = -7;
    println!("{}", temperature.abs());

    // Menentukan akar kuadrat suatu nilai.
    let square = 25;
    println!("{}", (square as f64).sqrt());

    // PERPANGKATAN(pow) dalam bahasa RUST.
    let base: i32 = 2;
    println!("{}", base.pow(3));

    let side: f64 = 1.5;
    println!("{}", side.powi(2));

    // PEMBULATAN(Rounding) dalam bahasa RUST.
   let vivi: f64 = 4.6;
    println!("{}", vivi.round());
    println!("{}", vivi.floor());
    println!("{}", vivi.ceil());

    use std::f64::consts::PI;

    let diameter_lingkaran =  67.7;
    let Keliling = PI * diameter_lingkaran;
    println!("{}", Keliling);

    // BOOLEAN dalam bahasa RUST.
    let apakah_amel_lesbian = false;
    let apakah_amel_straight = true;

    println!("apakah amel lesbian? {}", apakah_amel_lesbian); // false
    println!("apakah amel straight? {}", apakah_amel_straight); // true

    let umur = 16;
    let punya_claude_premium = umur >= 18;
    println!("Apakah aku boleh memiliki claude premium? {}", 
    punya_claude_premium); // false

    // IF & ELSE statement dalam bahasa RUST.
    let umur = 18;
    let punya_ktp = true;
    if umur >= 18 && punya_ktp == true {
        println!("kamu bisa melakukan pemilu");
    } else if umur >= 18 || punya_ktp == true{
        println!("Lapor RT/RW terdekat");
    } else {
        println!("Kamu masih belum cukup umur");
    }

    // IF & ELSE simplified
    let time = 20;
    let greeting = if time < 18 { "Good day." } else { "Good evening." };
    println!("{}", greeting);

    // NESTED IF dalam bahasa RUST.
    let age = 20;
    let has_ticket = true;

    if age >= 18 {
    println!("You are old enough.");
    if has_ticket {
        println!("Welcome to the concert!");
    } else {
        println!("You need a ticket.");
    }
    } else {
    println!("You are too young.");
    }

    // SWITCH/MATCH statement dalam bahasa RUST.
    let day = 4;
    match day {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sunday"),
        _ => println!("Invalid day."),
    };

    // Multiple Match.
    let hari = 7;
    match hari {
        1 | 2 | 3 | 5 => println!("Weekday"),
        6 | 7 => println!("Weekend"),
        _ => println!("Ini hari apa..."),
    }

    // Match dengan Range of Values.
    let usia = 16;
    match usia {
        0..=12 => println!("Bocah"),
        13..=19 => println!("Remaja"),
        _ => println!("Dewasa"),
    }

     // Match dengan RETURN Values.
    let harii = 4;
    let result = match harii {
                        1 => ("Monday"),
                        2 => ("Tuesday"),
                        3 => ("Wednesday"),
                        4 => ("Thursday"),
                        5 => ("Friday"),
                        6 => ("Saturday"),
                        7 => ("Sunday"),
                        _ => ("Invalid day."),
                    };
    println!("{}", result);
}
