export type * from './auth';
export type * from './navigation';
export type * from './ui';

export interface kategori {
    id: number;
    nama: string;
    deskripsi: string | null;
}

export interface produk {
    id: number;
    kategori_id: number;
    nama: string;
    deskripsi: string | null;
    harga: string;
    stok: number;
    gambar: string | null;
    masih_ada: boolean;
    kategori: kategori;
}