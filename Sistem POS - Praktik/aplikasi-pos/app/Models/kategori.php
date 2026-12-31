<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany; 

#[Fillable("nama", "deskripsi")]
class kategori extends Model
{
    public function produk(): HasMany
    {
        return $this->hasMany(Kategori::class);
    }   
}
