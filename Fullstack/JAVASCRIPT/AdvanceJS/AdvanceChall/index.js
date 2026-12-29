import { ambilSahamDAta } from './inisialisasi.js';

setInterval(function() {
    const dataSaham = ambilSahamDAta()
    renderTickerSaham(dataSaham)
}, 1500)

function renderTickerSaham(dataSaham) {
    const sahamDisplayNama = document.getElementById('nama')
    const sahamDisplaySimbol = document.getElementById('simbol')
    const sahamDisplayHarga = document.getElementById('harga')
    const sahamDisplayIconHarga = document.getElementById('icon-harga')
    const sahamDisplayWaktu = document.getElementById('waktu')

    const {nama, simbol, harga, waktu} = dataSaham
}