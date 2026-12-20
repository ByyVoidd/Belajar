fn main() {
    /* 
    Inside main(), complete the following steps:
        1. Use if, else if and else: print It is hot. if temperature is greater than 30, It is warm. if it is greater than 15, and It is cold. otherwise
        2. Create a variable named clothes with an if...else expression: "T-shirt" if temperature is greater than 15, otherwise "jacket"
        3. Print Wear a T-shirt. using clothes
    Note: In an if expression, the values inside the blocks have no semicolon, but the whole let line ends with one.
    */
    let temperature = 29;
    
    if temperature > 30 {
        println!("It is hot.");
    } else if temperature > 15 {
        println!("It is warm.");
    } else {
        println!("It is cold.");
    }

     
    let clothes = if temperature > 15 {"T-shirt"} else {"jacket"};
    println!("Wear a {}.", clothes);
}