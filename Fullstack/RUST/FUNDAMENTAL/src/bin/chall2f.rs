fn main() {
    /*
    There are 17 coins and 5 players. Inside main(), complete the following steps:
        1. Create a variable named each that stores coins / players
        2. Create a variable named left that stores coins % players
        3. Print Each player gets 3 coins. using each
        4. Print Coins left: 2 using left
        5. Print Any coins left? true using the comparison left > 0
    Note: Dividing two whole numbers gives a whole number. The % operator gives what is left over.
    */

    let each_that_stores_coins: u32 = 17 / 5;
    let left_that_stores_coins: u32 = 17 % 5;

    println!("Each player gets {} coins", each_that_stores_coins);
    println!("The are {} coins left", left_that_stores_coins);

    if left_that_stores_coins > 0 {
        println!("There are coins left");
    } else {
        println!("There are none left");
    }

}