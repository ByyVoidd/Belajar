fn main() {
    /*
    Inside main(), complete the following steps:
        1. Use a while loop that runs as long as count is greater than 0
        2. Inside the loop, print count and then make it 1 smaller with count -= 1;
        3. Skip the number 3: if count is 3, make it 1 smaller and use continue
        4. After the loop, print Liftoff!
    Note: Make count smaller before continue, or the loop never ends.
    */

    let mut count = 30;

    while count > 0 {
        if count == 3 {
            count -= 1;
            continue;
        }
         println!("{}", count);
        count -= 1;
    }
    println!("Liftoff!");
}