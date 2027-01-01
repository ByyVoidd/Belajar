<?php

namespace App\Http\Requests;

use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;

class UpdateProdukRequest extends FormRequest
{
    /**
     * Determine if the user is authorized to make this request.
     */
    public function authorize(): bool
    {
        return true;
    }

    /**
     * Get the validation rules that apply to the request.
     *
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            "nama" => ["required","string","max:255"],
            "deskripsi" => ["required","string","nullable"],
            "harga" => ["required","numeric","min:0.01"],
            "stok" => ["required","integer",",min:0"],
            "gambar" => ["max:2048","image","nullable"],
            "masih_ada"=> ["boolean"],
        ];
    }
}
