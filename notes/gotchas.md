# Jebakan

- **`process:code` bisa membuka Qoder, bukan VS Code.** Qoder memasang `code.cmd` di folder `bin`-nya, yang ada di PATH. Baca baris pertama `<program> --help`, yang berisi nama produk.
- **Belum dicek: editor yang dibuka mungkin ikut mati.** Host mematikan seluruh pohon proses begitu program yang dijalankan plugin selesai.
