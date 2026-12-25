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