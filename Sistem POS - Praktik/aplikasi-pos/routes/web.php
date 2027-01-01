<?php

use App\Http\Controllers\produkController;
use App\Http\Controllers\kategoriController;
use Illuminate\Support\Facades\Route;

Route::inertia('/', 'welcome')->name('home');

Route::middleware(['auth', 'verified'])->group(function () {
    Route::inertia('dashboard', 'dashboard')->name('dashboard');
    Route::resource('produk',produkController::class)->except(['create','show', 'edit']);
    // Route::resource('kategori', kategoriController::class)->except(['create','show', 'edit']);
    // Route::get('pos', [posController::class, 'index'])->name('pos.index');
    // Route::post('checkout', [checkoutController::class,'store'])->name('checkout');
    // Route::get('receipt/{sale}', [checkoutController::class, 'reciept'])->name('reciept');
});

require __DIR__.'/settings.php';
