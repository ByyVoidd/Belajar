import { kategori, produk } from "@/types";
import { useState } from "react";

interface Props {
    produks: produk[];
    kategoris: kategori[];
}

export default function ProdukIndex({produks, kategoris}: Props) {
    const [Showform, setShowForm] = useState(false);
    const [editing, setEditing] = useState<produk | null>(null);
}