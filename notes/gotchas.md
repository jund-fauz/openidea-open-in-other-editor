# Jebakan

- **`process:code` bisa membuka Qoder, bukan VS Code.** Qoder memasang `code.cmd` di folder `bin`-nya, yang ada di PATH. Baca baris pertama `<program> --help`, yang berisi nama produk.
- **Editor yang dibuka seharusnya tidak ikut mati, tapi belum dicoba di IDE.** Host mematikan proses yang masih menempel ke launcher setelah launcher selesai. Dari membaca kode host v0.1.62, editor yang dilepas launcher VS Code tidak termasuk.
