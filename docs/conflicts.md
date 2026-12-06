# PerfFusion - Laporan Konflik (Tahap C)

Status: keputusan yang sudah diambil dicatat di `docs/user-decisions.md`; daftar versi mesin ada di `config/conflicts.json`.

## Cara membaca laporan ini (versi awam)

Modul performa bekerja dengan mengubah "tombol pengaturan" di dalam Android (file di `/sys`, `/proc`, properti sistem, dan sejenisnya). Konflik terjadi kalau dua modul atau lebih mengubah tombol yang sama dengan nilai berbeda - seperti dua orang menyetir satu mobil. Nama file, perintah, dan tombol sengaja tidak diterjemahkan karena harus sama persis dengan aslinya.

Istilah singkat:
- **daemon** = program kecil yang jalan terus di latar belakang.
- **governor** = pengatur kecepatan CPU (mode hemat / seimbang / kencang).
- **JIT** = penerjemah kode saat aplikasi berjalan; **dexopt** = penyiapan aplikasi Android agar cepat dibuka.
- **WebUI** = halaman atau aplikasi untuk mengatur modul.
- **boot** = proses menyalakan HP; **bootloop** = HP gagal menyala normal dan berulang restart.
- **revert / cara membatalkan** = cara mengembalikan pengaturan ke semula.

Arti tanda (di sisi kiri ID dan di kolom **Keputusan**): ✅ = disetujui/beres (APPROVED), ❌ = ditolak/dihapus (REJECTED), ❓ = belum diputuskan (USER_DECISION_REQUIRED).

Catatan: ✅ dipetakan dari keputusan per peran di `docs/user-decisions.md` (penjadwalan -> AstralOpt, CPU governor -> AZenith, thermal -> AZenith thermalcore, WebUI -> APK AZenith, tweak dexopt/JIT DexFusion -> dipakai, AZenith -> dipakai penuh) dan dari pengaman boot bersama yang sudah diterapkan (lihat catatan implementasi di `user-decisions.md`). Stellar-Tweaks ditolak seluruhnya (C-STELLAR-01..05); konflik daemon (C-DAEMON-01) diputuskan: thread RT diaktifkan.

Tabel dipecah per 7 baris supaya judul kolom tetap dekat saat di-scroll.

| ID Konflik | ID Tweak | Modul/sumber | Yang dilakukan (persis) | Perangkat yang didukung | Klaim manfaat + bukti | Risiko / kerugian | Kenapa bentrok / tumpang tindih | Cara membatalkan | Keputusan |
|---|---|---|---|---|---|---|---|---|---|
| ✅ C-SCHED-01 | SCHED.AFFINITY.001 | AstralOpt `tune.rs` | menempelkan thread game ke inti CPU tertentu (little/big/prime) | HP Android arm64, semua chip | frame game lebih mulus (klaim pembuat, belum diukur) | thread bisa "kelaparan" tidak dapat giliran CPU; data cpuset bisa tertinggal | tiga modul menggeser thread yang sama | hentikan daemon, reboot | ✅ APPROVED (owner: AstralOpt) |
| ❌ C-SCHED-02 | SCHED.AFFINITY.101 | AsoulOpt yang dibawa Uperf | penempatan thread lewat AsoulOpt | arm64 | klaim manfaat yang sama | dua penjadwal saling berkelahi | sumber daya sama: penempatan thread | uninstall AsoulOpt | ❌ REJECTED (AsoulOpt dihapus, pakai AstralOpt) |
| ✅ C-SCHED-03 | CPU.GOV.301 | AZenith profilesettings | governor CPU per profil | luas | performa sesuai profil | bentrok dengan encore/uperf | sumber sama: `scaling_governor` | reset profil | ✅ SELESAI (governor: AZenith) |
| ✅ C-CPU-01 | CPU.GOV.201 | encore `service.sh` | menulis governor bawaan ke semua `cpu*/scaling_governor` | semua | mengembalikan governor yang wajar | menimpa governor modul lain | tombol (file) yang sama | governor bawaan yang sudah disimpan | ✅ SELESAI (governor: AZenith) |
| ✅ C-CPU-02 | CPU.GOV.301 | AZenith | governor per profil | luas | adaptif | sama | tombol yang sama | reset profil | ✅ SELESAI (AZenith) |
| ✅ C-THERM-01 | THERMAL.303 | AZenith thermalcore | belajar dan menyesuaikan panas secara adaptif | luas | suhu lebih stabil | bentrok dengan pengatur suhu bawaan pabrik | subsistem sama dengan tombol PPM milik encore | hapus props/config | ✅ SELESAI (AZenith thermalcore) |
| ✅ C-THERM-02 | THERMAL.202 | encore | `/proc/ppm/enabled` 0->1 + flag mitigasi | kebanyakan MediaTek | memperbaiki throttling yang bermasalah | bisa mematikan perlindungan panas | subsistem yang sama | n/a | ✅ SELESAI (pemenang: AZenith thermalcore) |

| ID Konflik | ID Tweak | Modul/sumber | Yang dilakukan (persis) | Perangkat yang didukung | Klaim manfaat + bukti | Risiko / kerugian | Kenapa bentrok / tumpang tindih | Cara membatalkan | Keputusan |
|---|---|---|---|---|---|---|---|---|---|
| ✅ C-GPU-01 | GPU.302 | AZenith | governor/frekuensi GPU | luas | performa game | bisa tidak stabil | tumpang tindih dengan penanganan GPU encore | reset profil | ✅ SELESAI (AZenith disertakan penuh) |
| ✅ C-WEBUI-01 | WEBUI.601 | DexFusion | halaman web pengaturan statis | semua | mode kompilasi per aplikasi | tidak ada | aplikasi pengaturan bersaing | n/a | ✅ SELESAI (referensi: APK AZenith) |
| ✅ C-WEBUI-02 | WEBUI.602 | encore | WebUI Vue | semua | UI pengaturan lengkap | tidak ada | aplikasi pengaturan bersaing | n/a | ✅ SELESAI (referensi: APK AZenith) |
| ✅ C-WEBUI-03 | WEBUI.603 | AZenith | APK manager | semua | UI aplikasi native | perlu pasang APK tambahan | aplikasi pengaturan bersaing | uninstall | ✅ SELESAI (referensi: APK AZenith) |
| ✅ C-DEX-01 | DEXOPT.401 | DexFusion | `debug.usejit=false` saat boot | semua | klaim "aplikasi lebih cepat dibuka", belum diukur | mematikan JIT; properti bawaan pabrik belum diverifikasi | satu-satunya modul yang menyentuh JIT | cabang OFF di `action.sh` | ✅ SELESAI (DexFusion dipakai, cabang boost) |
| ✅ C-BOOT-01 | BOOTGUARD.701 | AZenith | menonaktifkan modul setelah boot ke-2 | semua | anti-bootloop | mematikan seluruh modul gabungan | dua pengaman boot yang berdiri sendiri | aktifkan manual | ✅ SELESAI (satu pengaman bersama, 3 boot) |
| ✅ C-BOOT-02 | BOOTGUARD.702 | Uperf | menonaktifkan modul setelah boot ke-2 | semua | anti-bootloop | sama | sama | aktifkan manual | ✅ SELESAI (satu pengaman bersama, 3 boot) |

| ID Konflik | ID Tweak | Modul/sumber | Yang dilakukan (persis) | Perangkat yang didukung | Klaim manfaat + bukti | Risiko / kerugian | Kenapa bentrok / tumpang tindih | Cara membatalkan | Keputusan |
|---|---|---|---|---|---|---|---|---|---|
| ❌ C-INST-01 | MODULE.INSTALL.703 | Uperf | `magisk --install-module asoulopt.zip` | semua | optimasi thread tambahan | memasang modul kedua - tidak boleh di dalam modul gabungan | modul di dalam modul | n/a | ❌ DITOLAK (tidak dibawa) |
| ✅ C-DAEMON-01 | SCHED.RT.002 | AstralOpt | daemon jalan terus + thread RT (prioritas tinggi) | arm64 | boost game | baterai/panas, risiko RT | 4 daemon bersaing | stop | ✅ APPROVED (thread RT diaktifkan, 2026-12-06) |
| ❌ C-STELLAR-01 | SCHED.FEAS.801 | Stellar `stellar-daemon` | penjadwalan FEAS (klaim) | luas | frame mulus (klaim README, belum diukur) | daemon ke-5 yang menulis subsistem yang sama | sumber daya sama dengan AstralOpt/AZenith | `stellar-daemon clean all` | ❌ DITOLAK (Stellar tidak diaktifkan) |
| ❌ C-STELLAR-02 | CPU.GOV.802 / THERMAL.803 | Stellar | governor + thermal + DVFS (klaim) | luas | performa game (klaim) | bentrok dengan governor AZenith dan thermalcore | subsistem sysfs yang sama | `stellar-daemon clean tweaks` | ❌ DITOLAK (Stellar tidak diaktifkan) |
| ❌ C-STELLAR-03 | WEBUI.804 | Stellar `webroot/` | WebUI lewat aplikasi WebUI X eksternal | semua | UI pengaturan | UI ke-4; butuh aplikasi tambahan | bersaing dengan APK AZenith | n/a | ❌ DITOLAK (Stellar tidak diaktifkan) |
| ❌ C-STELLAR-04 | SETTINGS.805 | Stellar `uninstall.sh:8-12` | saat uninstall, mereset setelan global+secure untuk SEMUA paket | semua | tidak ada | menghapus setelan aplikasi lain di HP | langkah pembersihan yang berbahaya | tidak bisa dibatalkan | ❌ DITOLAK (Stellar tidak diaktifkan) |
| ❌ C-STELLAR-05 | (semua Stellar) | README Stellar | pembuatnya sendiri memperingatkan jangan menjalankan modul performa lain bersamaan | semua | n/a | merge justru skenario itu | keselamatan | n/a | ❌ DITOLAK (Stellar tidak diaktifkan) |

## Ringkasan bahasa awam

- **Penjadwalan thread (antrean kerja CPU)**: AstralOpt (penempatan thread/RT/uclamp), AsoulOpt (dibawa Uperf), profil AZenith, dan encore semuanya menggeser thread game yang sama. Seharusnya hanya satu yang mengatur.
- **Governor CPU (pengatur kecepatan CPU)**: encore menulis `scaling_governor` untuk setiap CPU; profil AZenith dan uperf powercfg juga mengubah kebijakan CPU. Ini bentrok langsung.
- **Thermal (panas)**: AZenith thermalcore belajar dan menyesuaikan; encore menyalakan PPM MediaTek dan flag mitigasi. Mereka bisa saling melawan, dan juga melawan pengatur panas bawaan pabrik.
- **WebUI (layar pengaturan)**: tiga UI bersaing (webroot DexFusion, webroot encore, APK AZenith). Harus dipilih satu (Tahap D).
- **Keamanan boot**: AZenith dan Uperf masing-masing mematikan modul pada boot kedua. Kalau digabung begitu saja, satu kegagalan mematikan semuanya.
- **Stellar-Tweaks** (ditambahkan belakangan): daemon-nya mengklaim penjadwalan FEAS, penggantian governor, thermal/DVFS, dan bypass charging - peran yang persis sudah diberikan ke AstralOpt dan AZenith. README-nya sendiri memperingatkan jangan menjalankan modul performa bersamaan. `uninstall.sh`-nya juga mereset setelan global/secure semua paket di HP. Daemon-nya binary jadi tanpa sumber, jadi apa yang persis ditulisnya tidak diketahui (UNKNOWN).
- **Uperf memasang AsoulOpt** sebagai modul di dalam modul; itu tidak boleh dibawa ke modul gabungan.

## Kombinasi yang secara teknis bisa jalan bersama (terbukti dari pemeriksaan kode)

- Properti dexopt DexFusion + penjadwal apa pun: sumber daya berbeda (properti vs cpuset), tidak ada tulisan yang sama. Tetap berisiko karena `debug.usejit=false` mengubah perilaku semua aplikasi.
- Properti MediaTek milik Uperf (`ro.mtk_perf_*`) + AstralOpt: sumber daya berbeda, tapi keduanya berorientasi MediaTek.
- WebUI saling eksklusif sebagai UI utama, tapi webroot encore bisa dipakai ulang sebagai satu-satunya UI sementara yang lain dibuang.

## Keputusan yang dibutuhkan dari user

1. Pemilik penjadwal: AstralOpt / AsoulOpt / AZenith / encore / tidak ada.
2. Pemilik governor CPU: encore / AZenith / uperf / tidak ada.
3. Pemilik thermal: AZenith thermalcore / encore / bawaan pabrik.
4. Referensi WebUI: encore / DexFusion / APK AZenith / tidak ada / desain baru.
5. Sertakan tweak dexopt/JIT DexFusion? (perilaku bawaan OFF)
6. Sertakan APK manager AZenith dan daemon-daemonnya?
7. Pakai satu pengaman boot bersama (3 boot gagal) menggantikan dua pengaman per modul?

## Yang sudah dijawab

Dicatat di `docs/user-decisions.md`: penjadwalan -> AstralOpt, CPU governor -> AZenith, thermal -> AZenith thermalcore, WebUI -> APK AZenith, tweak dexopt/JIT DexFusion -> dipakai, AZenith -> dipakai penuh.

Ditolak: seluruh Stellar-Tweaks (C-STELLAR-01..05) - daemon, WebUI, dan tweaknya tidak diaktifkan.
