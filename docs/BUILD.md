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
| `PerfFusion.apk` | `src/azenith/manager` | `./gradlew assembleRelease` |

Crates are not vendored; the build needs network access to crates.io.

## Signing (stable key = in-place updates)

The manager APK can only be updated without uninstalling when every build uses
the same signing key. CI reads it from GitHub Actions secrets:

| Secret | Content |
|---|---|
| `AZENITH_KEYSTORE_B64` | base64 of the keystore |
| `KS_PWD` | keystore and key password |
| `KS_ALIAS` | key alias |

The CI workflow runs `apksigner verify --verbose --print-certs` on each release
APK and records the certificate digest in the build log. Secret values are not
readable through the repository's Actions API, so secret presence must be
verified by the workflow warning and the signing-certificate output.

Create it once and back up both the keystore and the password (losing them means
users must uninstall the manager):

```sh
keytool -genkeypair -v -keystore azenith.jks -alias azenith \
  -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 azenith.jks > azenith.jks.b64
gh secret set AZENITH_KEYSTORE_B64 < azenith.jks.b64
gh secret set KS_PWD --body 'your-password'
gh secret set KS_ALIAS --body 'azenith'
```

Without the secret, CI falls back to the debug key: builds still work, but each
runner generates a different key, so a module update cannot install over the
old app. `customize.sh` then reinstalls it with `pm uninstall -k`, which keeps
app data. Installs signed with an older debug key need that one-time reinstall;
after switching to the stable key, updates install in place.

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
PerfFusion.apk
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
- The manager APK build, including the minified release variant (R8 rules).
