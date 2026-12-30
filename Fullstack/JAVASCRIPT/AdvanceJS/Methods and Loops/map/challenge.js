import { playlist } from "./data.js";

// 1. Challenge Mudah:
const Lagu =
playlist.map(function(lagu) {
    return lagu.lagu;
});
console.log("Daftar Lagu:", Lagu);

// 2. Challenge Menengah:
const infoLagu =
playlist.map(function(lagu) {
    return `${lagu.nama} - ${lagu.lagu} (${lagu.album})`
});
console.log("Info Lagu:", infoLagu);

// 3. Challenge Lanjutan:
const Ringkasan =
playlist.map(function(lagu) {
    return {
        artis: lagu.nama,
        judul: lagu.lagu,
    }
});
console.log("Ringkasan:", Ringkasan);
