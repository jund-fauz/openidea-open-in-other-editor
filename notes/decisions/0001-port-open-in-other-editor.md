# 0001: Port plugin Open in Editor dari JetBrains

- **Tanggal:** 2026-12-21
- **Status:** Berlaku

## Konteks

Pengguna meminta padanan `open-in-editor-plugin` (JetBrains, 1.0.0) untuk OpenIDEA, ditulis di `open-in-other-editor/`. Model plugin-nya berbeda (lihat dokumentasi plugin OpenIDEA), jadi beberapa bagian tidak bisa disalin apa adanya.

## Keputusan

- Perilaku inti sama: `<cli> <root> --goto <file>:<baris>:<kolom>`, dua perintah (editor bawaan dan pilih editor), empat menu, urutan deteksi mulai dari Qoder.
- Daftar editor tetap di manifest, satu izin `process:` opsional per editor, ditambah satu slot `process:custom-editor` untuk CLI lain.
- Editor bawaan dipilih di setelan; `Automatic` memakai editor terpasang yang pertama. Editor yang dipilih langsung dijalankan tanpa pengecekan.
- Deteksi memakai `--help`, supaya `code.cmd` milik Qoder tidak dikira VS Code.
- Shortcut `Ctrl+Alt+Shift+O`, karena `Ctrl+Alt+Shift+V` sudah dipakai OpenIDEA.
- File yang dipilih di Project view dan tidak sedang aktif di editor dibuka tanpa posisi, supaya editor tujuan tidak pindah ke baris 1.

## Alternatif yang ditolak

- **Tabel editor bebas di setelan:** plugin tidak boleh menjalankan path dari setelan, jadi tabelnya tidak akan berfungsi.
- **`process:` dengan path absolut:** bergantung pada lokasi pemasangan di satu komputer.
- **`host::start`:** proses yang masih dipegang plugin ikut dimatikan saat jendela ditutup.
- **Judul menu "Open in Qoder":** judul perintah statis.

## Konsekuensi

- Hanya satu editor tambahan yang bisa didaftarkan pengguna.
- Update editor yang mengubah file `.cmd`-nya meminta izin ulang.
- Editor yang tidak ada di PATH harus dipilih manual lewat Choose executable.

## Dampak ke API publik/SemVer

Versi pertama, 0.1.0. Id plugin, id perintah, dan kunci setelan menjadi antarmuka yang dipakai keymap dan setelan pengguna.
