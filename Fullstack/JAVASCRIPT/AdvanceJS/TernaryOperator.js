const exerciseTime = 20
const KamuGila = 40
// let message = ""

// if (exerciseTime < 20) {
//     message = "You need to try harder"
// } else {
//     message = "Doing good!"
// }

const message = exerciseTime < 30 ? "You need to try harder" : "You are doing good!" // condition ? truthy : falsy (if else)
const pesanMoral = KamuGila < 20 ? "Belajar lebih gila lagi" : 
                   KamuGila < 50 ? "Sudah lumayan gila" : 
                   "Kamu gila maksimal!!!"
                    // condition ? truthy : 
                    // condition ? truthy : 
                    // falsy (if, else if, else)

console.log(message)
console.log(pesanMoral)


const Tebakan = 3
const jawaban = 6

pesanTakMoral = Tebakan === jawaban ? "Correct!" : "Wrong!"
console.log(pesanTakMoral)