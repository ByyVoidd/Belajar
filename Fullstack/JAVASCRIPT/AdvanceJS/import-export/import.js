import { player as pl, cards, getRandomCard, jareneAmelngunu as Ar} from "./export.js"

console.log(pl.name)           // Amelia
console.log(cards)             // ["As", "Queen", "King"]
console.log(getRandomCard())   // Angka acak 1-13
console.log(Ar(["lahyo", "Aku ngomong opose", "Hihu"], "Hihu")) // Error karna di dalam export tidak ada apa apa.