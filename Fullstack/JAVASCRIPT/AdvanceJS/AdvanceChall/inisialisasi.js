export  function ambilSahamDAta() {
            return { 
                nama: "QtechAI",
                simbol: "QTA",
                harga: (Math.random()*3).toFixed(2),
                waktu: new Date().toDateString()
            }
        }