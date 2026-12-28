let ticket = 0

function getTicket() {
    return ++ticket
}

console.log(`guest 1, your ticket number is: ${getTicket()}`)
console.log(`guest 2, your ticket number is: ${getTicket()}`)
console.log(`guest 3, your ticket number is: ${getTicket()}`)