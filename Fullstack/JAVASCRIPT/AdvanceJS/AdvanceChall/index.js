import { ambilSahamDAta } from './inisialisasi.js'; // Impor data saham

setInterval(function() { // Jalankan berulang
    const dataSaham = ambilSahamDAta() // Ambil data saham
    renderTickerSaham(dataSaham) // Tampilkan ke halaman
}, 1500) // Tiap 1,5 detik

let hargaSebelum = null // Simpan harga sebelumnya

function renderTickerSaham(dataSaham) { // Fungsi render tampilan
    const sahamDisplayNama = document.getElementById('nama') // Elemen nama
    const sahamDisplaySimbol = document.getElementById('simbol') // Elemen simbol
    const sahamDisplayHarga = document.getElementById('harga') // Elemen harga
    const sahamDisplayIconHarga = document.getElementById('icon-harga') // Elemen ikon harga
    const sahamDisplayWaktu = document.getElementById('waktu') // Elemen waktu

    const {nama, simbol, harga, waktu} = dataSaham // Ambil properti objek

    const iconHargaDireksi = harga > hargaSebelum ? `gambar.hijau` : // Naik: hijau
                             harga < hargaSebelum ? `gambar.merah` : // Turun: merah
                             `gambar.abu` // Tetap: abu

    const iconHargaElemen = document.getElementById('img') // Elemen gambar
    iconHargaElemen.src = `img/${img_isi}` // Sumber gambar
    iconHargaElemen.alt = 'Direksi harga icon' // Teks alt gambar
    iconHargaElemen.innerHTML = "" // Kosongkan isi
    iconHargaDireksi.appendChild(iconHargaElemen) // Tambah elemen ikon

    sahamDisplayNama.innerText = nama // Tampilkan nama
    sahamDisplaySimbol.innerText = simbol // Tampilkan simbol
    sahamDisplayHarga.innerText = harga // Tampilkan harga
    sahamDisplayWaktu.innerText = waktu // Tampilkan waktu
} // Tutup fungsi