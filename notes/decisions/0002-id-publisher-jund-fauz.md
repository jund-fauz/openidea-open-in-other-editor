# 0002: ID plugin memakai publisher `jund-fauz`

- Tanggal: 2026-12-22
- Status: Berlaku

## Konteks

Registry plugin OpenIDEA (`l0ng-ai/openidea-plugins`) mewajibkan ID berawalan nama publisher, source publik, dan lisensi open source. Pengguna memilih `jund-fauz.*` dan lisensi yang sama dengan plugin lainnya.

## Keputusan

- ID `internal-tools.open-in-other-editor` menjadi `jund-fauz.open-in-other-editor`.
- Lisensi GPL-3.0-only, repo publik `jund-fauz/openidea-open-in-other-editor`.
- SDK diambil dari tag OpenIDEA `v0.1.62`, supaya repo ini bisa di-build sendiri.

## Alternatif yang ditolak

- **Publisher `internal-tools`:** tidak menunjukkan pemiliknya.

## Konsekuensi

OpenIDEA menganggapnya plugin baru: yang lama harus dihapus manual, dan setelan, izin, serta datanya tidak ikut pindah.

## Dampak ke API publik/SemVer

Tidak kompatibel dengan ID lama. Selama 0.x naik MINOR.
