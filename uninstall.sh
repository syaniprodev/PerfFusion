#!/system/bin/sh
#
# PerfFusion uninstall.sh - reverts every resource owned by the merged module.
# Safe to run repeatedly. Only module-owned paths/properties are touched.
#

q() {
    pkill -9 -f "$1"
}

# Root override exists only so mock tests never touch a real /data.
DATA_ROOT="${PERFFUSION_DATA_ROOT:-/data}"
ADB_ROOT="$DATA_ROOT/adb"
MODULE_DIR="${PERFFUSION_MODDIR:-$ADB_ROOT/modules/PerfFusion}"

# Stop module-owned daemons first.
q AstralOpt
q sys.azenith-rianixiathermalcore
q sys.azenith-service
q sys.azenith-appmonitoring

# Restore DexFusion-owned props from its ledger (original values only, never
# guessed defaults). The ledger lives in the module dir, so this must run
# before the module is removed.
DEXFUSION="$MODULE_DIR/bin/dexfusion.sh"
if [ -f "$DEXFUSION" ] && [ -f "$MODULE_DIR/state/dexfusion.ledger" ]; then
    MODDIR="$MODULE_DIR" sh "$DEXFUSION" off
fi

# Keep the config tree if thermal values changed outside the recorded state.
THERMAL_LEDGER="$ADB_ROOT/.config/AZenith/thermal.ledger"
if [ -f "$THERMAL_LEDGER" ] && [ ! -x "$MODULE_DIR/system/bin/sys.azenith-profilesettings" ]; then
    echo "Thermal restore unavailable; preserving $ADB_ROOT/.config/AZenith"
    exit 1
fi
if [ -x "$MODULE_DIR/system/bin/sys.azenith-profilesettings" ]; then
    "$MODULE_DIR/system/bin/sys.azenith-profilesettings" restorethermal || {
        echo "Thermal restore incomplete; preserving $ADB_ROOT/.config/AZenith"
        exit 1
    }
fi

# AZenith properties (same set as the source module).
resetprop | awk -F'[][]' '/persist\.sys\.azenith/ {print $2}' | while read -r prop; do
    resetprop -p --delete "$prop"
done

for prop in sys.azenith.state sys.azenith.service sys.azenith.litemode; do
    resetprop --delete "$prop" 2>/dev/null
done

for prop in persist.sys.rynx.learning_enabled persist.sys.rynx.thermalcore-bigdata.path; do
    resetprop -p --delete "$prop"
done

# DexFusion runtime props are restored above from its ledger. Anything left
# (external changes, no ledger) is kept: run `bin/dexfusion.sh off` before
# uninstalling if you want it handled first. See docs/user-decisions.md.

rm -rf \
    "$ADB_ROOT/.config/AstralOpt" \
    "$DATA_ROOT/AZenith" \
    "$DATA_ROOT/data/com.Perf.Fusion"
rmdir "$ADB_ROOT/.config/AZenith" 2>/dev/null

[ -d "$MODULE_DIR" ] && : > "$MODULE_DIR/remove"

pm uninstall com.Perf.Fusion >/dev/null 2>&1 &

for dir in "$ADB_ROOT/ap/bin" "$ADB_ROOT/ksu/bin"; do
    [ -d "$dir" ] || continue
    rm -rf "$dir/zx"
    rm -f "$dir/AstralOpt"
    find "$dir" -name "sys.azenith-*" -exec rm -f {} +
done

rm -f "$ADB_ROOT/service.d/.perffusion_cleanup.sh"
