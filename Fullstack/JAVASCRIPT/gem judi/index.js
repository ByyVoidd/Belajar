let firstCard = 10
let secondCard = 4
let sum = firstCard + secondCard
let hasBlackJack = false
let isAlive = true
let message = ""

let messageEl = document.getElementById("message-el")
let cardEl = document.getElementById("card-el")
let sumEl = document.getElementById("sum-el")

function startGame() {

   cardEl.textContent = "CARD: " + firstCard + " and " + secondCard
   sumEl.textContent = "SUM: " + sum
   if (sum <= 20) {
      message = "Do you wanna draw a new card?"
   } else if (sum === 21) {
      message = "Yippie! You got the Blackjack!"
      hasBlackJack = true
   } else {
      message = "You're out of the game!"
      isAlive = false
   }
   messageEl.textContent = message
}