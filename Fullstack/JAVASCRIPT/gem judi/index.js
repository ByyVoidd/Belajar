let firstCard = getRandomCard()
let secondCard = getRandomCard()
let cards = [firstCard, secondCard]
let sum = firstCard.value + secondCard.value
let hasBlackJack = false
let isAlive = true
let message = ""
let messageEl = document.getElementById("message-el")
let cardsEl = document.getElementById("card-el")
let sumEl = document.getElementById("sum-el")

function getRandomCard() {
   let randomNumber = Math.floor(Math.random() * 13) + 1
   if (randomNumber === 1) {
      return { name: "As", value: 11 }
   } else if (randomNumber === 11) {
      return { name: "Jack", value: 10 }
   } else if (randomNumber === 12) {
      return { name: "Queen", value: 10 }
   } else if (randomNumber === 13) {
      return { name: "King", value: 10 }
   } else {
      return { name: String(randomNumber), value: randomNumber }
   }
}

function startGame() {
   renderGame()
}

function renderGame() {
   cardsEl.textContent = "CARD: " 
      for (let i = 0; i < cards.length; i++) {
         cardsEl.textContent += cards[i].name + " "
      }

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

function newCard() {
   let card = getRandomCard()
   sum += card.value
   cards.push(card)
   renderGame()
}
