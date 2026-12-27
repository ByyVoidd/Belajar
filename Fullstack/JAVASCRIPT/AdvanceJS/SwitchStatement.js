function selectItem(item) {
    let price = 0

    switch (item) {
        case 'coffee':
            price = 4
            break
        case 'sandwiches':
            price = 5
            break
        case 'salad':
            price = 3
            break
        case 'Lemon Cake':
            price = 8
            break
        default:
            return `Sorry, we do not sell that item.`
    }
    return `You selected ${item}, that will be ${price}`
}

console.log(selectItem('Lemon Cake'))