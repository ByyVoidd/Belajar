export  function getStockData() {
            return { 
                nama: "QtechAI",
                symbol: "QTA",
                price: (Math.random()*3).toFixed(2),
                time: new Date().toDateString()
            }
        }