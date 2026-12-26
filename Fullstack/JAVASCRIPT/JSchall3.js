// let & const
// SETTING THE STAGE
const player = "Amelia"
const opponent = "Kaora"
const game = "MindGames"
let point = 0
let hasWon = false

// PLAYING THE GAME
point += 100
hasWon = true

// ANNOUNCING THE WINNER
if (hasWon) {
    console.log(`${player} got ${point} points and won the ${game} game!`)
} else {
    console.log(`The winner is ${opponent}! ${player} lost the game!`)
}

// log outs item in array

let myCourses = ["Jokowi", "Prabowo", "Ganjar", "Anies", "Netanyahu"]

function IniFungsi(arr) {
    for (let i = 0; i < arr.length; i++) {
        console.log(arr[i])
    }
}

IniFungsi(myCourses)

// Save to localstorage
// localStorage.setItem("EHIyaKepencetHehe", "9999")

let storagelokal = localStorage.getItem("EHIyaKepencetHehe")
console.log(storagelokal) // 9999

// evenListener & object in array
let data = [
    {
        player: "Amelia",
        skor: 32,
    },
    {
        player: "Viona",
        skor: 34
    }
]

// Mengambil elemen button dari HTML, lalu menyimpannya kedalam variabel
const janeBtn = document.getElementById("jane-btn")
// Menambah eventlistener untuk elemen button
janeBtn.addEventListener("click", function() {
    console.log(data[0].score) // Print skor milik Jane saat button diklik via data
})

// Kodenya error pastinya karna gaada HTMLnya.