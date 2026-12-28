function displayTrafficLight(light) {
    console.log(light)
}
setTimeout(displayTrafficLight, 3000, ("hijau"))
displayTrafficLight("anu")

function logAnswer(answer, point) {
    console.log(`The answer is ${answer} of course! If you got that right, give yourself ${point} points!`)
}

setTimeout(logAnswer, 3000, "Lima", 10)
