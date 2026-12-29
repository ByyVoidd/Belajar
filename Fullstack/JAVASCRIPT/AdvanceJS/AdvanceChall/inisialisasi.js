export  function ambilSahamDAta() { // Ekspor fungsi data saham
            return { // Kembalikan objek data
                nama: "QtechAI", // Nama saham
                simbol: "QTA", // Simbol saham
                harga: (Math.random()*3).toFixed(2), // Harga acak (2 desimal)
                waktu: new Date().toDateString() // Tanggal saat ini
            } // Tutup objek
        } // Tutup fungsi