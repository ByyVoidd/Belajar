const ages = [18, 29, 12, 34, 45]

const adult = ages.filter(function(age) {
    return age >= 18
});

const child = ages.filter(function(age) {
    return age < 18
})

console.log(adult)
console.log(child)