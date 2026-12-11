# PerfFusion - Progress Log

Aturan dari user: setiap kali bekerja, pelihara daftar **sudah / belum / ditanyakan / proses** di file ini.
Terakhir diperbarui: 2026-12-11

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
| 11 | Di mana marker "off" DexFusion disimpan agar tahan update modul? | Opsi A (2026-12-09): `/data/adb/.config/AZenith/dexfusion_off` - di luar folder modul, `off` menulis marker, `on` menghapusnya, `service.sh` membacanya saat boot |
| 12 | Apa yang terjadi pada thermal saat toggle OFF? | Restore dari ledger (2026-12-09): thermalcore tetap berjalan, nilai asli dipulihkan hanya jika nilai sekarang masih sama dengan yang diterapkan (pola `bin/dexfusion.sh`); bukan mematikan thermalcore |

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
- Preview UI manager AZenith (2026-12-06): `AZenith-preview/index.html` dibuat sebagai rekonstruksi HTML interaktif dari UI `AZenith/manager` (Compose) agar bisa dilihat di PC - 4 tab (Home, Apps, Tweaks, Settings), profile picker, color scheme (accent + AMOLED), device info, filter/cari app, bottom sheet, snackbar. Bukan APK asli, tidak menjalankan tweak; sintaks JS dicek dengan `node --check` (lulus).
- Build lewat GitHub Actions (2026-12-06): `AGENTS.md` mencatat bahwa APK, binary Rust dan ZIP modul di-build oleh `.github/workflows/build.yml` (ubuntu-latest, JDK 17, Android SDK, NDK r27c, Rust) - mesin lokal tidak punya Gradle/JDK/NDK.
- Rename package APK (2026-12-06): `zx.azenith` menjadi `com.Perf.Fusion` (applicationId, namespace, seluruh package Kotlin, direktori sumber `java/zx/azenith` -> `java/com/Perf/Fusion`, daemon Rust, shell, config, docs): 157 file di PerfFusion plus 3 referensi fixture di `tests/test_uninstall.sh`. Verifikasi statis: tidak ada sisa referensi `zx.azenith`, 134 file Kotlin dipindah dan setiap `package` cocok dengan direktorinya, semua JSON valid (kecuali `socs.json` yang memang sudah berisi key duplikat gs301/GS301 sejak awal), dan seluruh tes mock lulus (94 check, 0 gagal; supervisor 13 assert). Belum diverifikasi build: APK belum di-build dengan package baru (Gradle/JDK tidak tersedia).
- UI tweak modul gabungan (2026-12-06): APK manager sekarang punya entri **AstralOpt Scheduling** (subscreen baru `AstralOptSettingsScreen.kt`: RT on/off, RT scope, RT priority, WALT, boost, uclamp prime/big/all, schedtune prime/big) dan toggle **Dexopt / JIT boost** (menjalankan `bin/dexfusion.sh on|off`) di section Performance pada layar Tweaks. Nilai AstralOpt dibaca/ditulis ke `/data/adb/.config/AstralOpt/tune.conf` (baris lain dan komentar dipertahankan); daemon membaca file itu saat start, jadi nilai berlaku setelah reboot. Path modul yang masih menunjuk `/data/adb/modules/AZenith` di 17 file sumber manager diperbaiki menjadi `/data/adb/modules/PerfFusion`. Verifikasi statis saja: `strings.xml` valid, tidak ada nama string duplikat baru, brace seimbang; **APK belum di-build** (Gradle/JDK tidak tersedia) dan belum ada tes di perangkat. Entri AstralOpt dan toggle DexFusion juga sudah dimasukkan ke indeks pencarian aplikasi (`SearchIndex.kt`, grup AstralOpt).
- Perbaikan boot guard (2026-12-06): `count.sh` dikirim dengan `BOOTCOUNT=0` (sebelumnya 1, sehingga safe mode aktif setelah 2 boot gagal, bukan 3); `post-fs-data.sh` membekukan hitungan selama `safe_mode` ada dan mereset hitungan saat marker dihapus, sehingga retry "hapus safe_mode" yang didokumentasikan benar-benar berjalan. Override env khusus tes (`PERFFUSION_LOCK_FILE`, `AZENITH_CONFIG_DIR`, `PERFFUSION_DATA_ROOT`) ditambahkan dengan default perangkat tidak berubah.
- Ledger `bin/dexfusion.sh` (2026-12-06): mode `on` mencatat nilai asli setiap resource (prop, settings, device_config) sekali ke `$MODDIR/state/dexfusion.ledger` sebelum tulis pertama - re-apply tidak menimpa nilai asli. Mode `off` hanya memulihkan dari ledger dan hanya jika nilai saat ini masih sama dengan nilai yang pernah diterapkan; nilai yang diubah pihak lain dilaporkan sebagai konflik dan dibiarkan, original yang `<unset>` dihapus (`resetprop --delete`, `-p` untuk `persist.*`). Tanpa ledger, `off` tidak menulis apa pun (tidak ada lagi default tebakan 0/false). Daftar resource kini satu tabel `MANAGED`; banner dan bagian "Cek Tweak" tetap. Tes baru `tests/test_dexfusion_ledger.sh`: 25 check lulus (bash dan dash) mencakup off tanpa ledger, pencatatan sekali, restore, delete unset, konflik, dan drop entry yang sudah kembali ke original; suite utama 119 check lulus, supervisor tetap 13 assert.
- `uninstall.sh` memulihkan prop DexFusion dari ledger (2026-12-06): sebelum menghapus apa pun, jika `bin/dexfusion.sh` dan `state/dexfusion.ledger` ada, dijalankan `MODDIR=<modul> sh bin/dexfusion.sh off` - hanya nilai asli tervalidasi yang ditulis, konflik dibiarkan. Ledger berada di direktori modul sehingga ini satu-satunya kesempatan restore sebelum modul dihapus. Tes `test_uninstall.sh` ditambah 3 check: restore dari ledger, output "Dipulihkan: 1", dan prop tidak disentuh bila tidak ada ledger; total suite 122 check lulus, supervisor 13 assert.
- Input build workflow diverifikasi statis (2026-12-06): semua path yang dirujuk `.github/workflows/build.yml` ada (`src/astralopt/Astral`, `src/azenith/{archdaemon,binprofiles,thermalcore,sysdaemon}`, `manager/gradlew`, `azenithApplist.json`, META-INF) dan nama binary di Cargo.toml cocok dengan yang disalin (`AstralOpt`, `azenith-service`, `azenith-profilesettings`, `rianixia-thermalcore`, `azenith-appmonitoring`). Build tetap belum dijalankan (butuh CI).
- Push pertama ke `origin/main` (2026-12-06): repo `syaniprodev/PerfFusion` dibuat berisi commit `880cae4` (Stage E) setelah user memberi token baru; token lama di Windows Credential Manager dan PAT fine-grained gh tidak punya izin tulis (403), SSH port 22 diblokir jaringan.
- Build GitHub Actions sukses pertama (2026-12-06): run [47671335217](https://github.com/syaniprodev/PerfFusion/actions/runs/47671335217) hijau dalam 6m1s - kelima binary Rust (arm64-v8a), `AZenith.apk`, dan `PerfFusion.zip` berhasil di-build dan di-upload sebagai artifact `PerfFusion` (62.035.957 B). Dua kegagalan sebelumnya diperbaiki: (1) `android-actions/setup-android@v3` gagal karena paket SDK `tools` sudah dihapus -> `packages: platform-tools`; (2) `cargo ndk` gagal karena `cargo metadata` dijalankan di root repo -> build dijalankan dari direktori crate, dan `-p 29` diganti `--platform 29` karena `-p` di cargo-ndk 4.x berarti `--package`. Commit CI: `a88684c`, `688a2e4`, `811854c`.
- Update APK tanpa uninstall (2026-12-06): CI membangun `assembleRelease` dan menandatangani APK dengan keystore tetap dari secret `AZENITH_KEYSTORE_B64`/`KS_PWD`/`KS_ALIAS` (fallback ke debug key bila secret kosong); `customize.sh` memakai `pm uninstall -k` saat signature berubah agar data aplikasi dipertahankan; `docs/BUILD.md` menjelaskan pembuatan secret dan migrasi sekali. Belum diverifikasi build (butuh CI).
- Rebrand tampilan ke PerfFusion (2026-12-06): semua nama yang terlihat user diganti `AZenith` -> `PerfFusion` di 85 `res/values*/strings.xml` (2210 kemunculan, termasuk `app_name`/judul APK), judul notifikasi dan teks notifikasi daemon (`NOTIFY_TITLE`, pesan start/error/preload), deskripsi modul yang ditulis daemon saat runtime (`util.rs`), teks CLI (`cli.rs`, `bypass.rs`), nama file log dan backup, serta `AZenith.apk` -> `PerfFusion.apk` (`.github/workflows/build.yml`, `customize.sh`, `action.sh`, `MainActivity.kt`, `RootUtil.kt`, `docs/BUILD.md`). `module.prop` deskripsi ditulis ulang tanpa menyebut modul sumber; kredit sumber tetap di `author`. TIDAK diganti: package `com.Perf.Fusion` (sudah dari sesi sebelumnya), path config `/data/adb/.config/AZenith`, property `sys.azenith.*`, nama binary `sys.azenith-*`, log tag, nama class/composable, dan URL GitHub upstream. Verifikasi statis: 85/85 `strings.xml` valid dan tidak ada nama resource yang berubah, suite mock 122 check lulus, supervisor 13 assert lulus (`dash`); APK belum di-build (Gradle/JDK tidak tersedia).
- Perbaikan identitas/path daemon setelah rename (2026-12-06): `archdaemon` `core.rs` (`MODULE_PROP`/`MODULE_UPDATE`/`MODULE_REMOVE`), `ipc.rs` (watch inotify), `cli.rs` (restart service) dan `binprofiles` `utility/mod.rs` (restart `service.sh`) kini menunjuk `/data/adb/modules/PerfFusion`; `is_kanged` memeriksa `name=PerfFusion` dan `author=PerfFusion`; `FULL_VERSION` disamakan dengan `module.prop` (`0.1.0`) karena tidak ada lagi langkah CI yang menulis ulang `version.rs`. Tanpa ini `is_kanged`/`check_module_version` menghentikan daemon saat startup. Verifikasi: grep tidak menemukan sisa `/data/adb/modules/AZenith` di sumber aktif (hanya salinan provenance `src/azenith/mainfiles` dan README upstream), suite mock 122 check lulus, supervisor 13 assert lulus. Build Rust belum dijalankan (tidak ada toolchain di mesin ini).
- Push rename dan build CI (2026-12-06): commit `d3ad4fe` "Rebrand manager and module UI to PerfFusion" di-push ke `main`; run [47683200017](https://github.com/syaniprodev/PerfFusion/actions/runs/47683200017) (#6) sukses dalam ~8m40s - semua step lulus, termasuk Build Rust binaries, Build PerfFusion.apk (assembleRelease + R8) dan Package module zip. Artifact `PerfFusion` 19.572.835 B (~18,7 MB), `sha256:74baad02...39ab1b0` (sebelumnya 62.035.957 B). Ini membuktikan perubahan `archdaemon`/`binprofiles` dan APK terkompilasi, bukan bahwa tweak berjalan di perangkat.
- Sesi 2026-12-09 membuka ulang `progress.md` dan mengonfirmasi sisa pekerjaan nyata: marker off DexFusion agar bertahan reboot, toggle thermal on/off dengan restore tervalidasi, dan deteksi SoC -> `soc_type` untuk pemilihan tweak (ledger DexFusion dan restore saat uninstall sudah ada).
- Supervisor mock suite dijalankan ulang (2026-12-09): 13 assert lulus (`dash`, Git for Windows).
- File relevan dibaca (2026-12-09): `bin/dexfusion.sh`, `service.sh` (baris 64-65 membaca `$CONFIG_DIR/dexfusion_off`), `post-fs-data.sh` (`detect_device` menulis `SOC_FAMILY`), `archdaemon/src/startup.rs` (prop `persist.sys.azenithconf.DThermal`), `PreferencedTweakScreen.kt` (`distherm`, baseline `pref_DThermal`), dan `src/azenith/mainfiles/customize.sh` (pemetaan `soc_type`: 1 MediaTek, 2 Snapdragon, 3 Exynos, 4 Unisoc, 5 Tensor, 0 Unknown).
- Marker off DexFusion (2026-12-09): `bin/dexfusion.sh` di `run()` kini menulis `${AZENITH_CONFIG_DIR:-/data/adb/.config/AZenith}/dexfusion_off` saat `off` dan menghapusnya saat `on`; `service.sh` sudah melewati DexFusion saat marker ada.
- Tes marker DexFusion (2026-12-10): `tests/test_dexfusion_ledger.sh` memeriksa direktori sandbox yang sama dengan `run_sut` (`TEST_CONFIG_DIR` atau `$SANDBOX/azenith-config`); sebelumnya assertion membaca `AZENITH_CONFIG_DIR` yang tidak diekspor ke shell tes dan jatuh ke `/dexfusion_off`. Tes terkait lulus 27 check, 0 gagal, 0 skip via Git for Windows `sh.exe`.
- Penyelesaian sisa perbaikan (2026-12-11): `bin/dexfusion.sh` kini gagal sebelum mengubah tweak bila marker `dexfusion_off` tidak dapat disimpan/dihapus; tes marker/ledger tetap 27 check lulus.
- Toggle thermal langsung (2026-12-11): daemon menerapkan perubahan `disable_thermal` saat config berubah, dan kedua UI toggle mengubah config tanpa menandai reboot. OFF memulihkan hanya node `/sys/class/thermal/thermal_zone*/mode` dan `policy` yang tercatat; nilai dipulihkan hanya jika masih sama dengan yang diterapkan, konflik dipertahankan di ledger. Thermalcore tetap berjalan. Efek lama ke proses layanan, `/proc`, permission, serta node vendor lain tidak diterapkan karena tidak punya jalur restore aman yang tervalidasi.
- Wiring SoC otomatis (2026-12-11): `post-fs-data.sh` memetakan keluarga SoC terdeteksi ke `soc_type` 1-5; hasil unknown menjadi 0 sehingga dispatcher chipset tidak menjalankan tweak vendor. `tests/test_detection.sh` menguji semua mapping dan fallback; 42 check lulus.
- Verifikasi mock (2026-12-11): suite penuh `SUT_DIR=PerfFusion` lulus 141 check, 0 gagal/skip; shell syntax 8 check lulus dan `git diff --check` bersih. Rust/Android build tidak dijalankan karena `cargo`, Gradle/JDK tidak tersedia.
- Workflow CI (2026-12-11): ditambah langkah `apksigner verify --verbose --print-certs` agar build berikutnya memvalidasi APK dan mencatat fingerprint sertifikat. Perubahan lokal belum dikirim ke GitHub.

## Belum

- Unduh artifact `PerfFusion` dari CI ke lokal (butuh autentikasi GitHub; belum diunduh di sini).
- Uji boot di perangkat: belum pernah di-flash. Perlu cek daemon start (`is_kanged`/`check_module_version` lulus), manager terbuka (R8), tweak diterapkan, dan update tanpa uninstall.
- Verifikasi sertifikat APK untuk perubahan terbaru: menunggu CI setelah perubahan di-push. Akses untuk membaca nama Actions secrets ditolak GitHub (`HTTP 403`), jadi status signing key belum dapat dipastikan sebelum workflow berjalan.
- Cek sintaks shell: sudah jalan via `dash` (Git for Windows); `shellcheck` dan `mksh` (shell Android) belum tersedia.
- Tes runtime di perangkat (belum pernah di-flash).
- Pengukuran performa (tidak ada klaim performa).
- Build ulang lewat GitHub Actions untuk memverifikasi perubahan Rust dan Kotlin - menunggu persetujuan push; workflow baru akan memvalidasi sertifikat APK dan mencetak digest sertifikat.
- Tes thermal dan kecocokan SoC pada perangkat nyata - belum pernah di-flash; node yang didukung dan dampak thermal per kernel belum diverifikasi.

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
11. Push ke GitHub (2026-12-06): commit Stage E lalu tiga perbaikan workflow; setiap push memicu build otomatis.
12. Build CI ditonton sampai selesai (`gh run watch`); artifact diunduh ke `build/` (gitignored).
13. Sesi 2026-12-09 s.d. 2026-12-11: keputusan marker/thermal dicatat; marker DexFusion persisten diverifikasi 27 check; toggle thermal dengan ledger terbatas ke node thermal-zone serta wiring `SOC_FAMILY` -> `soc_type` selesai pada 2026-12-11. Suite mock penuh lulus 141 check. Rust/Android build dan uji perangkat belum dilakukan.

14. Sesi 2026-12-10 (Proses): pembersihan folder proyek - dihapus `PerfFusion/build/`, `node_modules/` root, `AZenith-preview/`, dan tiga HTML sekali pakai (~50 MB); sumber bukti, `.git`, `tests/`, dan `.env.local` dipertahankan.

15. Sesi 2026-12-11: marker DexFusion, restore toggle thermal berbasis ledger, dan wiring deteksi SoC ke `soc_type` diselesaikan. Mock suite 141 check lulus; verifikasi build CI dan perangkat nyata masih belum dilakukan.

16. Sesi 2026-12-11: `.github/workflows/build.yml` ditambah verifikasi `apksigner` dan `docs/BUILD.md` diperbarui. CI belum berjalan karena perubahan belum di-push; menunggu persetujuan eksplisit sesuai aturan Git proyek. Pemeriksaan `gh secret list` gagal `HTTP 403`, sehingga keberadaan signing secrets tidak diketahui.
17. Sesi 2026-12-11 (lanjutan): cek status - repo bersih, `main` sinkron dengan `origin/main` di `4fa16e7` (perubahan apksigner sudah ter-commit dan ter-push). Suite mock dijalankan ulang dengan `SUT_DIR=PerfFusion`: 141 check lulus (7 suite), supervisor `PASS` (13 assert). Build Rust/Android dan uji perangkat belum dilakukan.
18. Sesi 2026-12-11 (lanjutan): CI run 48709773512 pada `4fa16e7` gagal di step "Build Rust binaries" - `error[E0599]` di `src/azenith/binprofiles/src/prefs/mod.rs:699`: `nodes.keys()` dipanggil pada `BTreeSet<String>` (hasil `thermal_nodes()`), padahal `keys()` hanya ada di map. Perbaikan lokal: `for node in &nodes {` (tipe `node` tetap `&String`, semua pemakaian lain tidak berubah). Tidak ada toolchain Rust di mesin ini, jadi perbaikan belum dikompilasi lokal; perlu push + CI ulang untuk verifikasi (menunggu persetujuan user).

## Catatan

- Aturan "selalu buat daftar" ini hanya tercatat di file ini; belum ditambahkan ke `AGENTS.md` karena itu kontrak milik user. Tambahkan bila ingin berlaku otomatis di sesi berikutnya.
