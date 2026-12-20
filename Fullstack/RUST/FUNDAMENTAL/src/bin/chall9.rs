fn main() {
    /*
    Inside main(), complete the following steps:
        1. Create a mutable String named greeting from "Hello" with String::from()
        2. Add ", John" to the end of greeting with push_str()
        3. Add the character '!' with push()
        4. Use format!() to create a variable named info with the text Hello, John! has 12 characters. Use greeting and greeting.len()
        5. Print info
    Note: push_str() adds text (double quotes), and push() adds one character (single quotes).
    */
    let mut greeting = String::from("Hello");
    greeting.push_str(", John");
    greeting.push('!');
    let info = format!("{} has {} character.", greeting, greeting.len());
    println!("{}", info);
}