# User decisions (recorded)

Date: 2026-12-06

| Question | Decision |
|---|---|
| Scheduler / thread affinity owner | AstralOpt |
| CPU governor owner | AZenith |
| Thermal owner | AZenith thermalcore |
| WebUI reference | AZenith manager APK |
| DexFusion dexopt/JIT tweaks | Included |
| AZenith scope | Included fully (APK manager + daemons) |
| C-SCHED-01 vs C-SCHED-02 | Pakai C-SCHED-01 (AstralOpt); C-SCHED-02 (AsoulOpt dari Uperf) dihapus |
| C-STELLAR-01..05 | Ditolak semua - Stellar-Tweaks tidak diaktifkan |
| C-DAEMON-01 (thread RT AstralOpt) | Diaktifkan - thread RT (`SCHED_RR` prioritas 1, `rt=1`) tetap jalan; risiko tinggi (RT starvation, baterai/panas) diterima |

## Derived scope

- **Merged**: AZenith (full), AstralOpt (scheduling), DexFusion (dexopt/JIT).
- **Not merged**:
  - `Stellar-Tweaks` - C-STELLAR-01..05 ditolak; sumbernya tetap disalin di `src/stellar` sebagai bukti/provenance, tidak dipasang atau dijalankan.
  - `encore` - its core roles (governor, thermal, UI) were assigned to AZenith; no approved non-conflicting tweak remained.
  - `Uperf-Game-Turbo` - governor role assigned to AZenith; it bundles AsoulOpt, which conflicts with AstralOpt, and installs a nested module.

## Implementation notes (deviations, documented)

1. DexFusion's `action.sh` toggles on the current `debug.usejit`. A module can have only one `action.sh`, and the AZenith APK launcher won the WebUI decision, so the DexFusion commands live in `bin/dexfusion.sh on|off`.
2. DexFusion's `system.prop` (`debug.usejit=false`) is not copied. PerfFusion applies the DexFusion **boost** branch at boot instead; if that script fails, JIT stays at the ROM default rather than being left disabled.
3. AZenith and Uperf had their own "disable on second boot" guards. PerfFusion uses one shared 3-strike guard (`post-fs-data.sh` + `count.sh`) and enters persistent safe mode at 3 boots. Delete `/data/adb/modules/PerfFusion/safe_mode` to retry.
4. Two AZenith daemon config roots are kept because the binaries are prebuilt: `/data/adb/.config/AZenith` and `/data/adb/.config/AstralOpt`.
