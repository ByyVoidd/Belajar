## Apa itu REST API(representational State Transfer Application Programming Interface)?
### Standar atau gaya arsitektur yang paling umum digunakan untuk membuat WebAPI agar aplikasi dapat bertukar data dengan server secara rapi dan konsisten melalui protokol HTTP.

## CIRI UTAMA REST API:
### 1. Menggunakan alamat URL(endpoint) sebagai petunjuk data.
#### Contoh: ![alt text](image-1.png)
### 2. Memakai metode HTTP untuk menentukan aksi.
#### Contoh: ![alt text](image-2.png)
### 3. Format data ringan (biasanya dengan JSON).
#### Contoh: ![alt text](image-3.png)

## STATUS KODE DARI BALASAN SERVER REST API(Untuk tau berhasil atau tidaknya sebuah permintaan diproses dan dieksekusi).

### KELOMPOK KATEGORI STATUS:

| Kelompok | Kategori | Arti | Contoh Status Code |
| :--- | :--- | :--- | :--- |
| **`1xx`** | **Informational** | Permintaan diterima dan masih diproses. | `100 Continue` |
| **`2xx`** | **Success** | Permintaan berhasil diproses. | `200 OK`, `201 Created`, `204 No Content` |
| **`3xx`** | **Redirection** | Data pindah, perlu diarahkan ke URL lain. | `301 Moved Permanently`, `304 Not Modified` |
| **`4xx`** | **Client Error** | Kesalahan dari sisi pengirim (*frontend* / URL / data). | `400 Bad Request`, `401 Unauthorized`, `403 Forbidden`, `404 Not Found`, `409 Conflict`, `429 Too Many Requests` |
| **`5xx`** | **Server Error** | Masalah terjadi di sisi server (*backend*). | `500 Internal Server Error`, `502 Bad Gateway`, `503 Service Unavailable` |
