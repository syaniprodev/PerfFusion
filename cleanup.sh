#!/system/bin/sh
#
# PerfFusion cleanup.sh - copied to /data/adb/service.d/.perffusion_cleanup.sh
# Runs after boot when the module is disabled or removed.
#

MODDIR="/data/adb/modules/PerfFusion"

cleanup_modules() {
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
        "/data/adb/.config/AZenith" \
        "/data/adb/.config/AstralOpt" \
        "/data/AZenith" \
        "/data/data/com.Perf.Fusion"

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
    cleanup_modules
    rm -f /data/adb/service.d/.perffusion_cleanup.sh
fi
