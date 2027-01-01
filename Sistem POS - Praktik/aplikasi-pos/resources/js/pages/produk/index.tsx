import { Head, router } from "@inertiajs/react";
import { kategori, produk } from "@/types";
import { useState } from "react";

interface Props {
    produk: produk[];
    kategori: kategori[];
}

export default function ProdukIndex({produk, kategori}: Props) {
    const [Showform, setShowForm] = useState(false);
    const [editing, setEditing] = useState<produk | null>(null);

    function handleEdit(produk: produk) {
        setEditing(produk);
        setShowForm(true);
    }

    function handleDelete(produk: produk) {
        if (!confirm(`Delete "${produk.nama}"?`)) return;
        router.delete(`/produk/${produk.id}`)
        }
}


