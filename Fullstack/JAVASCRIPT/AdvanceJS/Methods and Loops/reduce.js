rainJanuaryByWeek = [10, 20, 0, 122]
const rain = rainJanuaryByWeek.reduce(function(total, currentElement) {
    console.log(total, currentElement)
    return total + currentElement
})

console.log(rain) // 152
console.log(rain/rainJanuaryByWeek.length) // rata-rata