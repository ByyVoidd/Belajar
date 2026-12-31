<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Override;

#[Fillable([
    "kategori_id",
    "nama",
    "deskripsi",
    "harga",
    "stok",
    "gambar",
    "masih_ada",
])]
class produk extends Model
{
    #[Override]
    protected function casts(): array
    {
        return [
            "harga"=> "decimal:2",
            "masih_ada"=> "boolean",
        ];
    }

    public function kategori(): BelongsTo
    {
        return $this->belongsTo(kategori::class);
    }
}
