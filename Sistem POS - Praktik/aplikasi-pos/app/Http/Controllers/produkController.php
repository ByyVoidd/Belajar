<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreProdukRequest;
use App\Models\kategori;
use App\Models\produk;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;

class produkController extends Controller
{
    
    public function index()
    {
        $produk = Produk::with("kategori")
                ->latest()
                ->get();
        $kategori = kategori::orderBy("nama")->get();

        return Inertia::render("produk/index",[
            "produk"=> $produk,
            "kategori"=> $kategori
        ]);
    }

    /**
     * Show the form for creating a new resource.
     */
    public function create()
    {
        //
    }

    /**
     * Store a newly created resource in storage.
     */
    public function store(StoreProdukRequest $request) : RedirectResponse
    {
        $data = $request->validated();

        if($request->hasFile("gambar")){
            $data["image"] = $request->file("gambar")->store("produk", "public");
        }

        Produk::create($data);

        return redirect()->route("produk.index");
    }

    /**
     * Display the specified resource.
     */
    public function show(produk $produk)
    {
        //
    }

    /**
     * Show the form for editing the specified resource.
     */
    public function edit(produk $produk)
    {
        //
    }

    /**
     * Update the specified resource in storage.
     */
    public function update(Request $request, produk $produk)
    {
        //
    }

    /**
     * Remove the specified resource from storage.
     */
    public function destroy(produk $produk)
    {
        //
    }
}
