const ExpensesandRefunds = [
    { deskripsi: "Beli Laptop", jumlah: 8000000, tahun: 2023 },
    { deskripsi: "Refund Mouse", jumlah: -150000, tahun: 2023 },
    { deskripsi: "Beli Keyboard", jumlah: 350000, tahun: 2024 },
    { deskripsi: "Beli Monitor", jumlah: 2500000, tahun: 2025 },
];

let totalSpent = 0;
const cutoffDate = 2025;

for (let i = 0; i < ExpensesandRefunds; i++) {
    const current = ExpensesandRefunds[i]

    if (current >= cutoffDate) {
        break
    } 
    if (current.jumlah > 0) {
        console.log(`${current.deskripsi}`)
        continue
    }

    totalSpent += current.jumlah
}

console.log(`Total spending yg dihabiskan ${totalSpent}`)