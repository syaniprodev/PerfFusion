# PerfFusion - Tweak Inventory (Stage A/B)

Status: Stage A/B complete; decisions in `docs/user-decisions.md`.

## Sources inspected

| Module | Source dir | Format | License | Evidence |
|---|---|---|---|---|
| AstralOptimization (AstralOpt) | `AstralOptimization/` | Magisk/KSU module + Rust daemon (arm64) | GPL-3.0 | SOURCE_CONFIRMED |
| AZenith | `AZenith/` | Magisk/KSU module + 4 Rust daemons + manager APK | Apache-2.0 | SOURCE_CONFIRMED |
| DexFusion Engine V6 | `DexFusion-Engine-V6/` | Magisk/KSU shell module + webroot | NO LICENSE FILE | SOURCE_CONFIRMED |
| encore | `encore/` | Magisk/KSU module + C++ daemon + Zygisk + WebUI | Apache-2.0 (module/jni) | SOURCE_CONFIRMED |
| Stellar-Tweaks | `Stellar-Tweaks/Stellar v22.0/` | Magisk/KSU/APatch module + prebuilt `stellar-daemon` + WebUI | Apache-2.0 | PARTIAL: scripts SOURCE_CONFIRMED, daemon UNKNOWN (closed binary) |
| Uperf Game Turbo | `Uperf-Game-Turbo/` | Magisk/KSU module + uperf binary + shell powercfg | Apache-2.0 | SOURCE_CONFIRMED |

## Normalized tweak records

| ID | Source | Mechanism | Value / behavior | Timing | Evidence | Risks | Revert |
|---|---|---|---|---|---|---|---|
| SCHED.AFFINITY.001 | AstralOpt `Astral/src/tune.rs:35`, `cpuset.rs` | cpuset `/dev/cpuset/AstralOpt/{little,big,prime,all}` + `sched_setaffinity` | game threads pinned per cluster; one prime thread per process | boot service, 1s poll while game | SOURCE_CONFIRMED | thread starvation, cpuset leftover | daemon stops at reboot; no explicit restore of cpuset |
| SCHED.RT.002 | AstralOpt `policy.rs`, `schedctl.rs` | `sched_setscheduler` SCHED_RR | rt_priority=1, scope=prime | per game thread | SOURCE_CONFIRMED | RT starvation if misapplied | `sched.restore_all()` on SIGTERM only |
| SCHED.UCLAMP.003 | AstralOpt `policy.rs` | uclamp min (sched_setattr) or `/dev/stune` | prime=512, big=256, all=0; stune 50/20 | per game thread | SOURCE_CONFIRMED | boost may increase heat | restore on stop |
| SCHED.WALT.004 | AstralOpt `walt.rs` | WALT sysctls | enabled if WALT detected | boot | SOURCE_CONFIRMED | kernel-dependent | not captured |
| MTK.FPSGO.005 | AstralOpt `fpsgo.rs` | MTK FPSGO hard migrate | best-effort | per game pid | SOURCE_CONFIRMED | MTK-only | not captured |
| SCHED.AFFINITY.101 | Uperf `magisk/modules/asoulopt.zip` | installs AsoulOpt module (thread affinity) | separate module | install time (volume key) | SOURCE_CONFIRMED | installs a second module | uninstall AsoulOpt |
| CPU.GOV.201 | encore `module/service.sh:74` | `tee` to `/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor` | restores default governor to ALL cpus | boot after sys.boot_completed | SOURCE_CONFIRMED | overwrites governor chosen by other modules | stores default in `/data/adb/.config/encore/default_cpu_gov` |
| THERMAL.202 | encore `module/service.sh:78-83` | `/proc/ppm/enabled` 0 then 1 (MTK) + mitigation flags | PPM reset; DISABLE_DDR_TWEAK, NO_PERFORMANCE_CPUGOV, QCOM_NO_GPU_POWERSAVE | boot | SOURCE_CONFIRMED | toggles thermal policy | n/a |
| CPU.GOV.301 | AZenith `sys.azenith-profilesettings` | profile-based governor/CPU settings | profile dependent | daemon | SOURCE_CONFIRMED (binary behavior not fully traced) | overlaps encore/uperf | profile reset |
| THERMAL.303 | AZenith `thermalcore` | Rynx thermal monitor with learning | adaptive thermal policy | daemon | SOURCE_CONFIRMED (config paths) | long-running daemon, writes thermal nodes | uninstall.sh deletes props/config |
| GPU.302 | AZenith `thermalcore`/profiles | GPU frequency/governor | profile dependent | daemon | INFERRED | GPU instability | profile reset |
| DEXOPT.401 | DexFusion `system.prop:2`, `action.sh` | `debug.usejit=false` at boot; action toggles ~40 dexopt/JIT props | e.g. `dalvik.vm.usejit true`, `persist.sys.dex2oat.threads 4` | boot + manual action | SOURCE_CONFIRMED | disables JIT by default; unverified vendor props | action has OFF branch |
| MTK.PROP.501 | Uperf `magisk/system.prop` | `ro.mtk_perf_simple_start_win=0` etc. | 3 props | boot | SOURCE_CONFIRMED | MTK-only | module uninstall |
| WEBUI.601 | DexFusion `webroot/index.html` | static web UI | per-app compile mode | manual | SOURCE_CONFIRMED | none | n/a |
| WEBUI.602 | encore `webroot/` | Vue WebUI | settings, games, lite mode | manual | SOURCE_CONFIRMED | none | n/a |
| WEBUI.603 | AZenith `manager/` APK `com.Perf.Fusion` | native Android manager app | profiles, game space, settings | manual | SOURCE_CONFIRMED | extra APK install | uninstall.sh |
| BOOTGUARD.701 | AZenith `post-fs-data.sh:30-51` | boot counter, disables module on 2nd boot | `BOOTCOUNT>1` -> `disable` | post-fs-data | SOURCE_CONFIRMED | can disable after one failed boot | manual enable |
| BOOTGUARD.702 | Uperf `post-fs-data.sh` | `flag/need_recuser` disables module on 2nd boot | same pattern | post-fs-data | SOURCE_CONFIRMED | can disable after one failed boot | manual enable |
| MODULE.INSTALL.703 | Uperf `setup.sh:104-135` | `magisk --install-module asoulopt.zip` | installs AsoulOpt | install | SOURCE_CONFIRMED | not allowed inside merged module | n/a |
| SCHED.FEAS.801 | Stellar `README.md:43-49` | FEAS frame-aware affinity (author claim) | UNKNOWN - daemon is a prebuilt binary | daemon at boot (`service.sh:7-10`) | DOCUMENTED_ONLY | overlaps every scheduler owner | `stellar-daemon clean all` (uninstall.sh:17) |
| CPU.GOV.802 | Stellar `README.md:55` | GPU/CPU governor per profile (Powersaving/Balanced/Gaming) | UNKNOWN - prebuilt binary | daemon | DOCUMENTED_ONLY | overlaps AZenith governor owner | `stellar-daemon clean tweaks` |
| THERMAL.803 | Stellar `README.md:58` | bypass charging, DVFS limits (author claim) | UNKNOWN | daemon | DOCUMENTED_ONLY | thermal owner is AZenith | `stellar-daemon clean tweaks` |
| WEBUI.804 | Stellar `webroot/` + `action.sh:8-26` | WebUI X / KSU WebUI / MMRL launcher | external WebUI apps | manual | SOURCE_CONFIRMED (launcher only) | fourth competing UI | n/a |
| SETTINGS.805 | Stellar `uninstall.sh:8-12` | on uninstall, `cmd settings reset global/secure <pkg>` for every package seen in `dumpsys settings` | destructive, broad | uninstall | SOURCE_CONFIRMED | resets settings of ALL packages, not only Stellar's | irreversible |
| DAEMON.806 | Stellar `libs/arm64-v8a/stellar-daemon` (2.161.600 B), `libs/armeabi-v7a/stellar-daemon` (1.468.736 B) | prebuilt daemon, started by `service.sh:10`; no source in the module | actual sysfs writes UNKNOWN | boot +35 s | UNKNOWN | unverifiable behavior; acts on governor/thermal/scheduling per README | `stellar-daemon clean all` |
| MOUNT.807 | Stellar `system/bin/` | empty dir; installer symlinks daemon there | nothing mounted | install | SOURCE_CONFIRMED | none | n/a |

Stellar's own README (`README.md:35-37`) warns to avoid running concurrent third-party performance modules - which is exactly what a merge with AZenith/AstralOpt/DexFusion does.

## Not inspected / limitations

- AZenith daemons are prebuilt binaries; only source of `sysdaemon`/`thermalcore` inspected partially. Exact sysfs writes of `sys.azenith-service` are not fully traced.
- Uperf `uperf` is a prebuilt binary; per-SOC JSON semantics not fully traced.
- encore `encored` is C++ source; full sysfs write list not yet enumerated.
- Stellar-Tweaks: after the folder was renamed, the full tree was read. All shell scripts, `common/functions.sh` (MMT Extended boilerplate), `webroot/` and both `stellar-daemon` binaries are visible. The daemon has no source in the module, so its exact sysfs/property writes are UNKNOWN; only its README claims exist.
