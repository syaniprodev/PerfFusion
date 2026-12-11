#!/system/bin/sh
#
# PerfFusion cleanup.sh - copied to /data/adb/service.d/.perffusion_cleanup.sh
# Runs after boot when the module is disabled or removed.
#

MODDIR="/data/adb/modules/PerfFusion"
CONFIG_DIR="/data/adb/.config/AZenith"

cleanup_modules() {
    if [ -x "$MODDIR/system/bin/sys.azenith-profilesettings" ]; then
        "$MODDIR/system/bin/sys.azenith-profilesettings" restorethermal || {
            log -t PerfFusion "thermal restore incomplete; preserving config and cleanup script"
            return 1
        }
    elif [ -f "$CONFIG_DIR/thermal.ledger" ]; then
        log -t PerfFusion "thermal restore binary unavailable; preserving config and cleanup script"
        return 1
    fi

    resetprop | awk -F'[][]' '/persist\.sys\.azenith/ {print $2}' | while read -r prop; do
        resetprop -p --delete "$prop"
    done

    for prop in sys.azenith.state sys.azenith.service sys.azenith.litemode; do
        resetprop --delete "$prop" 2>/dev/null
    done

    for prop in persist.sys.rianixia.learning_enabled persist.sys.rianixia.thermalcore-bigdata.path; do
        resetprop -p --delete "$prop"
    done

    until [ "$(getprop sys.boot_completed)" = "1" ]; do sleep 2; done
    pm uninstall com.Perf.Fusion >/dev/null 2>&1

    rm -rf \
        "/data/adb/.config/AstralOpt" \
        "/data/AZenith" \
        "/data/data/com.Perf.Fusion"
    rmdir "$CONFIG_DIR" 2>/dev/null

    for dir in "/data/adb/ap/bin" "/data/adb/ksu/bin"; do
        [ -d "$dir" ] || continue
        rm -rf "$dir/zx"
        rm -f "$dir/AstralOpt"
        find "$dir" -name "sys.azenith-*" -exec rm -f {} +
    done
}

if [ -f "$MODDIR/disable" ]; then
    cat "$MODDIR/module.prop.orig" > "$MODDIR/module.prop"
    rm -f /data/adb/service.d/.perffusion_cleanup.sh
elif [ ! -d "$MODDIR" ]; then
    if cleanup_modules; then
        rm -f /data/adb/service.d/.perffusion_cleanup.sh
    fi
fi
