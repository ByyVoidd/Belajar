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

    let coin = 17;
    let players = 5;
    let each = 17 / 5;
    let left = 17 % 5;

    println!("Each player gets {} coins", each);
    println!("The are {} coins left", left);
    println!("Any coins left? {}", left > 0);
}