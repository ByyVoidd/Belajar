// Praktik object menggunakan kunci dan memanggil fungsi.
    let person = {
        name: "Amelia",
        age: 16,
        country: "Indonesia",
    }

    function logData() {
        console.log(person.name + " is " + person.age + " years old and live in " +  person.country)
    }

    logData()

// Praktik if else dengan umur.
    let age = 16

    if (age < 6) {
        console.log("free")
    } else if (age < 18) {
        console.log("child discount")
    } else if (age < 27) {
        console.log("student discount")
    } else if (age < 67) {
        console.log("full price")
    } else {
        console.log("senior citizen discount")
    }

// Praktik for loop.
    let largeCountries = ["China", "India", "USA", "Indonesia", "Pakistan"]

    for (let i = 0; i < largeCountries.length; i++) {
        console.log("- " + largeCountries[i])
    }

// Memperbaiki array.
    let negoroGedeTok = ["Tuvalu", "India", "USA", "Indonesia", "Monaco"]
    negoroGedeTok.pop()
    negoroGedeTok.push("China")
    negoroGedeTok.shift()
    negoroGedeTok.unshift("Pakistan")
    console.log(negoroGedeTok)

// Logika Operator
    let tanggal = 13
    let dinoku = "Minggu"

    if (tanggal === 13 && dinoku === "Jum'at") {
        console.log("Ojok ocol timbang digowo")
    } else {
        console.log("Ocol o wes karepmu bah")
    }

// Function random items dari array
    let tangan = ["gunting", "batu", "kertas"] // isi 3 variabel

    function NgacakTangan() {
        let tanganRandom = Math.floor(Math.random() * 3) // Pembulatan dan pengacakan variabel tangan
        return tangan[tanganRandom] // outputnya
    }
  
    console.log(NgacakTangan(tangan))

    