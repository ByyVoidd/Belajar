## Apa itu WebAPI(Web Application Programmming Interface)?
### Antarmuka atau jembatan yang memungkinkan dua aplikasi berbeda atau kode Javascript di browser untuk saling berkomunikasi dan bertukar data melalui HTTP.

## Terdapat dua jenis:

## 1. BROWSER API(API bawaan browser)
### Fitur siap pakai yang disediakan browser agar Javascript bisa berinteraksi dengan halaman web, perangkat, atau data lokal. Contoh:
#### DOM API: [document.getElementById("isi")] dan [.textContent] untuk mengubah isi halaman HTML.
#### STORAGE API: [localStorage] untuk menyimpan data kecil di browser agar tidak hilang saat halaman di-refresh.
#### FETCH API: [fetch(https://isi)] untuk mengambil data dari server lain.
#### GEOLOCATION/MEDIA API: untuk meminta lokasi pengguna, kamera, atau mikrofon.

## 2. Third-party/REST Web API(API dari server lain)
### Layanan data di internet yang bisa diakses lewat URL tertentu, biasanya menggunakan format data JSON.
#### USER: memesan data lewat [fetch(isi)].
#### Web API(pelayan): membawa permintaanmu ke dalam server/database, lalu mengembalikan data yang diminta.

## Contoh:
![alt text](image.png)
#### Kode diatas meminta data ke sebuah alamat Web API, mengubah balasannya dari format JSON menjadi Object javascript, lalu mebampilkannya di console.

