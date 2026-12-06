# Building PerfFusion

The module tree is complete, but the Android binaries are **not built** in this
workspace: no Rust, Java, Android NDK, bash or 7z is installed here. Nothing in
this repository has been flashed or tested on a device.

## Required toolchain

- Rust (stable) + `cargo-ndk` + Android NDK (arm64-v8a target `aarch64-linux-android`)
- JDK 17+ and the Android SDK for the manager APK
- `zip` to package the module

## Binaries and their sources

| Output in `libs/arm64-v8a/` | Source crate | Build |
|---|---|---|
| `AstralOpt` | `src/astralopt/Astral` | `cargo ndk -t arm64-v8a build --release`, copy `target/aarch64-linux-android/release/AstralOpt` |
| `sys.azenith-service` | `src/azenith/archdaemon` | `cargo ndk -t arm64-v8a build --release --bin azenith-service` |
| `sys.azenith-profilesettings` | `src/azenith/binprofiles` | `cargo ndk -t arm64-v8a build --release` |
| `sys.azenith-rianixiathermalcore` | `src/azenith/thermalcore` | `cargo ndk -t arm64-v8a build --release --bin rianixia-thermalcore` |
| `sys.azenith-appmonitoring` | `src/azenith/sysdaemon` | `cargo ndk -t arm64-v8a build --release` |
| `AZenith.apk` | `src/azenith/manager` | `./gradlew assembleRelease` (or `compile_apk` from the AZenith tree) |

Crates are not vendored; the build needs network access to crates.io.

## Packaging

Module zip layout:

```
module.prop
customize.sh
verify.sh
service.sh
post-fs-data.sh
action.sh
cleanup.sh
uninstall.sh
count.sh
tune.conf
bin/dexfusion.sh
config/...
META-INF/com/google/android/update-binary
META-INF/com/google/android/updater-script
AZenith.apk
azenithApplist.json
libs/arm64-v8a/AstralOpt
libs/arm64-v8a/sys.azenith-service
libs/arm64-v8a/sys.azenith-profilesettings
libs/arm64-v8a/sys.azenith-rianixiathermalcore
libs/arm64-v8a/sys.azenith-appmonitoring
```

## Not verified

- Shell syntax (no `sh`/`shellcheck` in this workspace).
- Device boot, daemon interaction, sysfs writes.
- Governor/thermal arbitration at runtime.
- The AZenith APK build.
