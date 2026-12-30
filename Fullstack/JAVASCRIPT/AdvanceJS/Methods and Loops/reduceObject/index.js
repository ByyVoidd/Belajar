import { keranjang } from "./reduceObject";

function biayaBelanja(keranjang) {
    const totalBiaya = keranjang.reduce(function(total, beli) {
        return total + beli
    }, 0)
    return totalBiaya.harga
}

console.log(biayaBelanja(keranjang))