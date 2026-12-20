fn main() {
    /*
    Inside main(), complete the following steps:
        1. Create a variable named difficulty that gets its value from match level
        2. Match 1 to "Easy", 2 or 3 to "Medium" (use |), and 4 to "Hard"
        3. Use _ to match all other values to "Unknown"
        4. Print Difficulty: Medium using difficulty
    Note: When match gives a value to a variable, end the match block with };. 
    */
    let level = 3;
    let difficulty = match level {
        1 => "easy",
        2 | 3 => "medium",
        4 | 5 => "hard", 
        _ => "Unknown",
    };

    println!("Difficulty: {}", difficulty);
}