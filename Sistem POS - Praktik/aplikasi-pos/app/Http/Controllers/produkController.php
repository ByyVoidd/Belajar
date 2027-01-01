<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreProdukRequest;
use App\Http\Requests\UpdateProdukRequest;
use App\Models\kategori;
use App\Models\produk;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request; 
use Illuminate\Support\Facades\Storage;   
use Inertia\Inertia;

class produkController extends Controller
{
    
    public function index()
    {
        $produk = produk::with("kategori")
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


    public function store(StoreProdukRequest $request) : RedirectResponse
    {
        $data = $request->validated();

        if($request->hasFile("gambar")){
            $data["gambar"] = $request->file("gambar")->store("produk", "public");
        }

        produk::create($data);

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
    public function update(UpdateProdukRequest $request, produk $produk) : RedirectResponse
    {
        $data = $request->validated();

        if ($request->hasFile("gambar")){
            if ($produk->image){
                Storage::disk("public")->delete($produk->image);
            }
            $data["image"] = $request->file("gambar")->store("produk","public");
        }
        
        $produk->update($data);

        return redirect()->route("produk.index");
    }
    
    public function destroy(produk $produk)
    {
        if ($produk->image){
            Storage::disk("public")->delete($produk->image);
        }

        $produk->delete();

        return redirect()->route("produk.index");
    }
}
