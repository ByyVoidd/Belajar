// Lanjutan dari JSchall3 karna tadi enggak bisa dirun.
function generateSentence(desc, arr) {
    let baseString = `The ${arr.length} ${desc} are `
    const lastIndex = arr.length - 1
    for (let i = 0; i < arr.length; i++) {
        if (i === lastIndex) {
            baseString += arr[i]
        } else {
        baseString += arr[i] + ", "
        }
    }
    return baseString
}

const Ngawi = generateSentence("The most well known jomok", ["Rusdi", "Amba", "Fuad", "Rizky", "Farhan", "Sigit", "Faiz"])
console.log(Ngawi)

/* 
innerHTML = adalah properti di JavaScript yang digunakan untuk membaca 
            atau mengubah isi suatu elemen beserta tag HTML-nya (seperti 
            <b>, <br>, <li>, dan lainnya).
contoh = let pesanEl = document.getElementById("pesan")
            pesanEl.innerHTML = "Kamu <b>menang</b>!"
*/

// Rounding numbers (Tidak bisa dirun karna tidak ada HTMLnya)
const totalPrice = 420.228229393867
const btn = document.getElementById("price-btn")
btn.textContent = `Beli ${Number(totalPrice).toFixed(2)}` // 420.22 Membulatkan menjadi dua angka dibelakang koma
// Number: Convert string ke number


