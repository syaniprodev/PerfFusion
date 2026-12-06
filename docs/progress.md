# PerfFusion - Progress Log

Aturan dari user: setiap kali bekerja, pelihara daftar **sudah / belum / ditanyakan / proses** di file ini.
Terakhir diperbarui: 2026-12-06

## Ditanyakan

| # | Pertanyaan | Jawaban |
|---|---|---|
| 1 | Setup REA dan Ponytail? | REA skill dipasang global (`C:\Users\User\.agents\skills\reverse-engineer-anything`, v42). Ponytail dipasang di `.kilo/skills/ponytail/SKILL.md`. |
| 2 | Siapa pemilik scheduling/affinity? | AstralOpt |
| 3 | Siapa pemilik CPU governor? | AZenith |
| 4 | Siapa pemilik thermal? | AZenith thermalcore |
| 5 | WebUI referensi? | AZenith manager APK |
| 6 | Sertakan tweak dexopt/JIT DexFusion? | Ya |
| 7 | Sertakan AZenith? | Ya, penuh (APK + daemon) |
| 8 | Stellar sudah ada kodenya, ulangi merge - apa perannya? | Ditolak - C-STELLAR-01..05 tidak dipakai (2026-12-06) |
| 9 | Kenapa webroot Stellar-Tweaks tidak bisa dibaca? | Setelah folder diganti nama menjadi `Stellar v22.0`, semua akses (shell dan tool file) berhasil. Sebelumnya setiap proses shell yang menyentuh subfolder lama menggantung. |
| 10 | C-DAEMON-01: aktifkan thread RT AstralOpt? | Ya - thread RT (`SCHED_RR`, prioritas 1, `rt=1`) diaktifkan (2026-12-06) |

## Sudah

- Membaca `AGENTS.md` dan mengikuti kontrak proyek.
- Inspeksi 6 modul sumber (Stage A) - lihat `tweak-inventory.md`.
- Normalisasi tweak dan pencatatan bukti (SOURCE_CONFIRMED / INFERRED / UNSUPPORTED).
- Conflict scan (Stage C) - lihat `conflicts.md` dan `config/conflicts.json`.
- Merekam keputusan user - `user-decisions.md`.
- Membuat struktur `PerfFusion/` dan menyalin sumber terpilih (719 file, ~15,7 MB) ke `src/`.
- Menulis script modul: `customize.sh`, `service.sh`, `post-fs-data.sh`, `action.sh`, `cleanup.sh`, `uninstall.sh`, `verify.sh`, `count.sh`, `tune.conf`, `bin/dexfusion.sh`.
- Menulis manifest: `config/tweaks.json`, `config/conflicts.json`.
- Menulis `docs/BUILD.md`.
- Validasi JSON: `tweaks.json` dan `conflicts.json` berhasil di-parse (PowerShell `ConvertFrom-Json`).
- Menyalin `META-INF/com/google/android/{update-binary,updater-script}`.
- Scan ulang Stellar setelah rename: seluruh isi terbaca - scripts, `common/functions.sh`, `webroot/` (index.html, lang, aset) dan 2 binary `stellar-daemon` (arm64-v8a 2.161.600 B, armeabi-v7a 1.468.736 B). `system/bin/` kosong.
- Menyalin seluruh Stellar ke `PerfFusion/src/stellar` via robocopy (berhasil setelah rename).
- Menambah record Stellar di `tweak-inventory.md` (DAEMON.806, MOUNT.807) dan konflik C-STELLAR-01..05.
- `conflicts.md` ditulis ulang dalam bahasa Indonesia awam (istilah teknis seperti path/perintah tetap asli), termasuk ringkasan, kombinasi kompatibel, dan daftar keputusan.
- Keputusan user (2026-12-06): C-SCHED-01 dipakai (penjadwal = AstralOpt), C-SCHED-02 dihapus (AsoulOpt/Uperf tidak dipakai). Tidak ada kode yang perlu dihapus karena AsoulOpt memang tidak pernah disertakan.
- `conflicts.md` diberi tanda status di sisi kiri ID dan di kolom Keputusan: ✅ selesai, ❌ ditolak, ❓ belum diputuskan (13 ✅, 2 ❌, 6 ❓). Tabel dipecah menjadi 3 bagian (7 baris per bagian) dengan header berulang agar mudah dibaca saat di-scroll.
- `conflicts.html` dibuat sebagai versi baca di browser: header tabel menempel saat scroll (position: sticky), warna baris sesuai status, tanpa JavaScript.
- Supervisor tunggal (2026-12-06): `service.sh` ditulis ulang tanpa proses supervisor yang menetap - daemon owner dinyalakan sekali lewat `start_once` (binary hilang/gagal tidak memblokir boot), lalu `exec` ke `sys.azenith-service --run` sehingga shell digantikan (0 RAM/CPU tambahan setelah start), tanpa polling loop, tunggu boot dengan `sleep 5`.
- Tes supervisor berbasis mock: `tests/supervisor_test.sh` - 13 assert lulus dengan `dash` (Git for Windows): start sekali, urutan exec, reset boot counter, safe mode tidak menyalakan daemon, binary hilang di-skip, daemon gagal tidak memblokir service.

- Keputusan user (2026-12-06): C-STELLAR-01..05 ditolak semua - Stellar-Tweaks tidak diaktifkan (sumber tetap di `src/stellar` sebagai provenance). `conflicts.md`, `conflicts.json`, `tweaks.json` dan `user-decisions.md` diperbarui.
- Keputusan user (2026-12-06): C-DAEMON-01 - thread RT AstralOpt diaktifkan (tidak ada perubahan kode: `tune.conf` sudah default `rt=1`, `rt_scope=prime`, `rt_priority=1`). `conflicts.md`, `conflicts.html`, `conflicts.json` dan `user-decisions.md` diperbarui.
- `AGENTS.md` akar proyek dirapikan (2026-12-06): ditambah status Stage A-D selesai dan Stage E berjalan, peta direktori/status per modul sumber, sisa pekerjaan nyata, dan lokasi harness tes; workflow bertahap A-E yang sudah selesai diringkas menjadi aturan tetap; tautan setup Ponytail/REA yang tidak diperlukan dibuang; aturan progress log, bukti, boot safety, tes, git, dan laporan dipertahankan.
- Tes mock di `tests/` (root, 2026-12-06): harness + lingkungan palsu (`getprop`, `uname`, `setprop`, `pkill`, `pm`, sysfs, device-tree), validasi `config/conflicts.json` (file asli + fixture), cek sintaks 8 script, boot guard, deteksi perangkat, dan `uninstall.sh`. Hasil `SUT_DIR=PerfFusion`: 94 check lulus, 0 skip; `tests/supervisor_test.sh` tetap 13 assert lulus.
- Deteksi perangkat read-only (2026-12-06): `post-fs-data.sh` menulis `device.env` (`SOC_FAMILY`, `SOC_CONFIDENCE`, `SOC_EVIDENCE`) dari `ro.board.platform`/`ro.hardware`, `ro.soc.manufacturer`, dan device-tree `compatible`; identifier tak dikenal -> `unknown` (fail-closed), tanpa menulis node hardware.
- Perbaikan boot guard (2026-12-06): `count.sh` dikirim dengan `BOOTCOUNT=0` (sebelumnya 1, sehingga safe mode aktif setelah 2 boot gagal, bukan 3); `post-fs-data.sh` membekukan hitungan selama `safe_mode` ada dan mereset hitungan saat marker dihapus, sehingga retry "hapus safe_mode" yang didokumentasikan benar-benar berjalan. Override env khusus tes (`PERFFUSION_LOCK_FILE`, `AZENITH_CONFIG_DIR`, `PERFFUSION_DATA_ROOT`) ditambahkan dengan default perangkat tidak berubah.

## Belum

- Build binary Android: `AstralOpt`, `sys.azenith-*` (Rust + NDK tidak tersedia di mesin ini).
- Build `AZenith.apk` (Java/Gradle tidak tersedia).
- Packaging ZIP modul.
- Cek sintaks shell: sudah jalan via `dash` (Git for Windows); `shellcheck` dan `mksh` (shell Android) belum tersedia.
- Ledger prop untuk `bin/dexfusion.sh`: mode `off` masih menulis default tebakan (0/false), bukan nilai asli (kandidat perbaikan terpisah). Restore state node dimiliki daemon (`AstralOpt` `restore_all()`, AZenith pending-restore), jadi tidak diduplikasi di shell.
- Tes runtime di perangkat (belum pernah di-flash).
- Pengukuran performa (tidak ada klaim performa).

## Proses

1. `AGENTS.md` dibaca dan dijadikan acuan.
2. Cek `node`/`npm` -> tersedia; `npx rea-agents setup --skill --yes` -> REA skill terpasang (v42, 207 tools).
3. Skill Ponytail dibuat di `.kilo/skills/ponytail/SKILL.md`.
4. Inspeksi file tiap modul (manifest, scripts, config, sumber Rust/C++).
5. Inventaris dan tabel konflik ditulis ke `docs/`.
6. Pertanyaan keputusan diajukan; 6 keputusan dicatat.
7. Sumber terpilih disalin dengan robocopy; script modul gabungan ditulis.
8. JSON divalidasi; struktur akhir diperiksa.
9. User melaporkan file modul Stellar sudah ada -> inspeksi ulang -> subfolder hang -> user mengganti nama folder menjadi `Stellar v22.0` -> scan ulang berhasil -> seluruh isi Stellar disalin ke `src/stellar` -> record dan konflik diperbarui.
10. Diagnosa (2026-12-06): hang hanya terjadi pada folder Stellar yang lama; setelah rename menjadi `Stellar v22.0`, shell dan robocopy kembali normal.

## Catatan

- Aturan "selalu buat daftar" ini hanya tercatat di file ini; belum ditambahkan ke `AGENTS.md` karena itu kontrak milik user. Tambahkan bila ingin berlaku otomatis di sesi berikutnya.
