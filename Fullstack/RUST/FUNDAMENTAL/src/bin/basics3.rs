fn main() {
    // LOOP dalam bahasa RUST.

    // LOOP secara general
    let mut hitung = 1;
    loop {
        println!("I love you");
        if hitung == 3 {
            break;
        } 
        hitung += 1;
    }
    /*
    1. Kode ini mencetak "Hello World!" sebanyak 3 kali.
    2. Kode ini memakai penghitung (counter) untuk melacak berapa kali perulangan sudah berjalan.
    3. Penghitung dimulai dari 1 (let mut count = 1;).
    4. Setiap kali perulangan berjalan, penghitung bertambah 1: (count += 1;).
    5. Saat mencapai 3, perulangan berhenti.
    */

    // WHILE LOOP dalam bahasa RUST. 
    let mut count = 1;

    while count <= 100 {
        println!("I love you {} times!", count);
        count += 1;
    }

    // WHILE LOOP (False condition).
    let hitungan = 5;

    while count <= 5 {
        println!("This won't be printed");
    }

    //Stop WHILE LOOP menggunakan BREAK.
    let mut num = 1;

    while num <= 10 {
        if num == 8 {
            break;
        }
        println!("Nomer ini ke {}", num);
        num += 1;
    }

    // Skip nilai dalam WHILE LOOP menggunakan CONTINUE.
    while num <= 10 {
        if num == 6 {
            num += 1;
            continue;
        }
        println!("Number: {}", num);
        num += 1;
    }

    // FOR LOOP dalam bahasa RUST.
    for i in 1..10 {
        println!("i is {}", i);
    } // 1 2 3 4 5 (6 tidak ikut)

    for i in 1..=6 {
        println!("i is {}", i);
    } // 1 2 3 4 5 6 (6 ikut karna ada "=")

    // BREAK dan CONTINUE dalam FOR LOOP.
    for i in 1..=10 {
        if i == 3 {
            continue; // skip 3
        }
        if i == 5 {
            break;
        }
        println!("is num {}", i);
    }

    // NESTED LOOP / loop didalam loop.
    for i in 1..=5 {
        println!("{}", i);
        for j in 1..=3 {
            println!("{}", i);
        }
    }

    // Tabel Perkalian dengan FOR LOOP.
    for i in 1..=3 {
        for j in 1..=3 {
            print!("{} ", i * j);
        }
        println!();
    }

    // LOOP LABEL
    'outer: for i in 1..=3 {
    for j in 1..=3 {
        if i * j == 4 {
        println!("Found 4 at i = {}, j = {}", i, j);
        break 'outer;
        }
    }
    }
    println!("Done");

    // RECURSION, fungsi yang memanggil dirinya sendiri.
    fn countdown(number: i32) {
    if number > 0 {
        println!("{}", number);
        countdown(number - 1);
    } else {
        println!("Liftoff!");
    }
    }

    fn main() {
    countdown(5);
    }

    // HALTING CONDITION, dimana fungsi stop memanggil dirinya sendiri.
    fn down(number: i32) {
    println!("{}", number);
    down(number - 1); // Never stops
    }

    // Pertambahan dalam sebuah fungsi
        fn sum(number: i32) -> i32 {
    if number > 0 {
        number + sum(number - 1)
    } else {
        0
    }}

    let result = sum(10);
    println!("{}", result);

    // FAKTORIAL
    fn factorial(number: u64) -> u64 {
    if number > 1 {
        number * factorial(number - 1)
    } else {
        1
    }}

     println!("{}", factorial(5));
}