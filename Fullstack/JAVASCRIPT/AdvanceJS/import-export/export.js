export const player = {
    name: "Amelia",
    age: 16,
    country: "Indonesia"
}

export const cards = ["As", "Queen", "King"]

export function getRandomCard() {
    return Math.floor(Math.random() * 13) + 1
}

export default function jareneAmelngunu(arr, kataKunci) {
    return arr.filter(function(trip) {
        return trip.description.toLowerCase().includes(kataKunci)
    })
}