fn main() {
    /*
    Inside main(), complete the following steps:
        1. Create a variable name of type &str with the value "Liam"
        2. Create a variable age of type u32 with the value 25
        3. Create a variable height of type f64 with the value 1.85
        4. Create a variable grade of type char with the value 'A'
        5. Create a variable is_student of type bool with the value true
        6. Print all five variables in this order with one println!(): Name: Liam, Age: 25, Height: 1.85, Grade: A, Student: true
    Tip: Write the type after a colon, like let age: u32 = 25;. A char uses single quotes, text uses double quotes.
    */

    let name: &str = "liam";
    let age: u32 = 25;
    let height: f64 = 1.85;
    let grade: char = 'A';
    let is_student: bool = true;
    println!("name: {}, age: {}, height: {}, grade: {}, student: {}", name, age, height, grade, is_student);
}