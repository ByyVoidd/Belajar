let firstName = "Citra"
let lastName = "Amelia"

let fullName = firstName + " " + lastName
console.log(fullName)

function greetName() {
    console.log("Hello there, " + firstName + "!")
}
greetName()

let myPoints = 2

function add3Points() {
    myPoints += 3
}

function remove1Points() {
    myPoints -= 1
}

add3Points()
add3Points()
add3Points()
remove1Points()

console.log(myPoints)

// if else nightclub
let age = 16

if (age >= 21) {
    console.log("Welcome to the nightclub!")
} else {
    console.log("You are not allowed to enter the club!")
}

// if else king
let anu = 100

if (anu < 100) {
    console.log("Not eligible")
} else if ( anu == 100) {
    console.log("Here is yout birthday card from the King!")
} else {
    console.log("Not eligible, you already gotten one!")
}

// If else game remi
let firstCard = 10
let secondCard = 11
let sum = firstCard + secondCard

if (sum  <= 20) {
    console.log("Do you want to draw a new card?")
} else if (sum === 21 ) {
   console.log("Wohoo! You've got the blackjack!") 
} else {
   console.log("You're out of the game!")
}

