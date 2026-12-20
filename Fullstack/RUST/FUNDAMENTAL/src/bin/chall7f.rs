fn main() {
    /* 
    Inside main(), complete the following steps:
        1. Use a for loop with the range 1..=10 to print the even numbers. Skip the odd numbers with continue (a number is odd if i % 2 != 0)
        2. Create a mutable variable named sum with the value 0
        3. Use a second for loop to add the numbers 1 to 5 to sum
        4. After the second loop, print Sum: 15 using sum
    Note: 1..=10 includes 10, but 1..10 stops at 9.
    */

    for i in 1..=10 {
        if i % 2 != 0 {
            continue;
        }
        println!("{}", i);
    }

    let mut sum = 0;
    for i in 1..=5 {
        sum += i;
        println!("Sum: {}", sum);
    }
}