let errorParagraph = document.getElementById("error")
console.log(errorParagraph)

function purchase() {
    console.log("Button clicked")
    errorParagraph.textContent = "Something wrong, please try again!"
}



