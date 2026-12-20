fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn area(width: i32, height: i32) -> i32 {
    width * height
}

fn main() {
    /*
    Complete the following steps:
        1. Create a function named greet with one parameter name of type &str. It prints Hello, followed by the name and !
        2. Create a function named area with two i32 parameters, width and height. It returns width * height as an i32
        3. In main(), call greet("Jenny")
        4. In main(), call area(4, 5), store the result in a variable, and print Area: 20
    Note: Create the functions outside main(). The last line of area has no semicolon, so its value is returned.
    */
    
    greet("Jenny");
    let sum = area(4, 5);
    println!("Area: {}", sum);
}