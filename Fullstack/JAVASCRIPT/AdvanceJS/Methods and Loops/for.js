const char1 = {
    jabatan: "president",
    nama: "Amelia",
    abiliti: ["hihu", "hiha", "haha"]
}

for (let anu in char1) {
    console.log(anu) // jabatan, nama, abiliti
    console.log(char1[anu]) // president, Amelia, [hihu, hiha, haha]
} 

const digidaw = Amelia

for (let wadaw of digidaw) {
    console.log(wadaw) // A m e l i s
}

// PERBEDAAN FOR IN DAN FOR OF

// for in:
// - Mengiterasi key / nama properti (pada object) atau index (pada array).
// - Cocok digunakan untuk object.
// - Tidak disarankan untuk array jika urutan/index penting karena bisa ikut membaca properti tambahan di prototype.

// for of:
// - Mengiterasi value / nilai secara langsung.
// - Hanya bisa digunakan untuk data yang iterable (seperti Array, String, Map, Set).
// - Tidak bisa langsung digunakan pada plain object (seperti char1 di atas), kecuali lewat Object.keys() / Object.values() / Object.entries().

const char2 = [{
    jabatan2: "president",
    nama2: "Amelia",
    abiliti2: ["hihu", "hiha"]
    },
    {
    jabatan2: "wakil",
    nama2: "Aulia",
    abiliti2: ["hihe", "hika"]
    },
    {
    jabatan2: "anggota",
    nama2: "Aisya",
    abiliti2: ["hihy", "hiku"]
    },
]
// FOR EACH

char2.forEach(function(character) {
    console.log(character)
})
// Output:
// { jabatan2: 'president', nama2: 'Amelia', abiliti2: [ 'hihu', 'hiha' ] }
// { jabatan2: 'wakil', nama2: 'Aulia', abiliti2: [ 'hihe', 'hika' ] }
// { jabatan2: 'anggota', nama2: 'Aisya', abiliti2: [ 'hihy', 'hiku' ] }

char2.forEach(function(character) {
    console.log(character.abiliti2) // Output: [ 'hihu', 'hiha' ], [ 'hihe', 'hika' ], [ 'hihy', 'hiku' ]
    character.abiliti2.forEach(function(abil) {
        console.log(abil)
    })
})

// Output NESTED FOREACH LOOP:
// hihu
// hiha
// hihe
// hika
// hihy
// hiku

char2.forEach(function(namaa, index) {
    console.log(index, namaa.nama2) // Output: 0 Amelia, 1 Aulia, 2 Aisya
})

