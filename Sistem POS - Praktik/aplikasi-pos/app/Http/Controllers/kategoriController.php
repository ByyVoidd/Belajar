<?php

namespace App\Http\Controllers;

use App\Models\kategori;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;

class kategoriController extends Controller
{
    public function index()
    {
        $kategori = kategori::orderBy('nama')->get();

        return Inertia::render('kategori/index', [
            'kategori' => $kategori,
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $data = $request->validate([
            'nama' => ['required', 'string', 'max:255'],
            'deskripsi' => ['nullable', 'string'],
        ]);

        kategori::create($data);

        return redirect()->route('kategori.index');
    }

    public function update(Request $request, kategori $kategori): RedirectResponse
    {
        $data = $request->validate([
            'nama' => ['required', 'string', 'max:255'],
            'deskripsi' => ['nullable', 'string'],
        ]);

        $kategori->update($data);

        return redirect()->route('kategori.index');
    }

    public function destroy(kategori $kategori): RedirectResponse
    {
        $kategori->delete();

        return redirect()->route('kategori.index');
    }
}
