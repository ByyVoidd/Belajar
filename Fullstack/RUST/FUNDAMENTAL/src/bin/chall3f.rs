fn main() {
    /*
    A person can enter if they are 18 or older and have a ticket. Inside main(), complete the following steps:
        1. Create a variable named is_adult that stores age >= 18
        2. Create a variable named can_enter that stores is_adult && has_ticket
        3. Print Can enter? true using can_enter
        4. Use if and else: print Welcome! if can_enter is true, otherwise print Sorry, no entry.
    Note: && gives true only when both values are true. 
    */

    let is_adult = 18;
    let has_ticket = true;
    
    if is_adult >= 18 && has_ticket == true {
        println!("Wellcome!")
    } else {
        println!("Sorry, no entry.")
    }
}