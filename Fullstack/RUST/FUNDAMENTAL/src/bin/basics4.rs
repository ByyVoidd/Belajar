fn main() {
    // FUNCTION dalam bahasa RUST.
    fn Amelia() {
        println!("Hello World!");
    }

    Amelia();

    // FUNCTION dengan parameter.
    fn sapa(name: &str) {
        println!("Halo, namaku {}", name);
    }

    sapa("Amelia");

    // FUNCTION dengan nilai RETURN.
    fn persegi_panjang( panjang: i32, lebar: i32, tinggi: i32) -> i32 {
        return panjang * lebar * tinggi;
    }

    let sum = persegi_panjang(4, 5, 8);
    print!("Volume persegi panjang adalah: {}", sum);

    // Scope dalam bahasa RUST.
    

}