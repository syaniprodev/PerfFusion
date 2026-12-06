#
# PerfFusion - merged Magisk/KernelSU module installer
# Base: AZenith customize.sh (Apache-2.0, Zexshia). AstralOpt (GPL-3.0), DexFusion (no license file).
#

SKIPUNZIP=1

MODULE_CONFIG="/data/adb/.config/AZenith"
ASTRAL_CONFIG="/data/adb/.config/AstralOpt"
HM_DIR="/data/adb/hybrid-mount"
HM_CONFIG="$HM_DIR/config.toml"
API_LEVEL=$(getprop ro.build.version.sdk)
readonly APK_COMP="$MODPATH/AZenith.apk"
readonly TMP_DIR="/data/local/tmp"
readonly TMP_APK="$TMP_DIR/AZenith_install.apk"
readonly APP_PKG="com.Perf.Fusion"

_prepare_apk() {
    if [ ! -f "$APK_COMP" ]; then
        echo "[!] APK not found at $APK_COMP" >&2
        return 1
    fi
    cp "$APK_COMP" "$TMP_APK" || return 1
    chmod 644 "$TMP_APK" || return 1
    return 0
}

_cleanup_apk() {
    [ -f "$TMP_APK" ] && rm -f "$TMP_APK"
}

install_manager() {
    local apk_path="$1"
    local app_name="$2"
    local tmp_log="$TMP_DIR/install_log.txt"

    (
        install_output=$(pm install -r -d --user 0 "$apk_path" 2>&1)
        if ! echo "$install_output" | grep -iq "Success"; then
            install_output=$(cmd package install -r -d --user 0 "$apk_path" 2>&1)
        fi
        if echo "$install_output" | grep -iqE "UPDATE_INCOMPATIBLE|INCONSISTENT_CERTIFICATES|signatures do not match"; then
            echo "[!] APK signature changed; keeping app data during reinstall..."
            pm uninstall -k --user 0 "$APP_PKG" >/dev/null 2>&1 \
                || cmd package uninstall -k --user 0 "$APP_PKG" >/dev/null 2>&1
            install_output=$(pm install -r -d --user 0 "$apk_path" 2>&1)
            if ! echo "$install_output" | grep -iq "Success"; then
                install_output=$(cmd package install -r -d --user 0 "$apk_path" 2>&1)
            fi
        fi
        echo "$install_output" > "$tmp_log"
    ) &
    local pid=$!
    wait "$pid" 2>/dev/null

    local result
    [ -f "$tmp_log" ] && result=$(cat "$tmp_log")
    rm -f "$tmp_log"

    if echo "$result" | grep -iq "Success"; then
        echo "[v] $app_name installed successfully"
        return 0
    fi
    echo "[!] Failed to install $app_name"
    echo "  Log: $(echo "$result" | head -n 2)"
    echo "! Run module Action or install the APK manually"
    return 1
}

abort_api() {
  echo ""
  echo "! Installation Aborted"
  echo "! AZenith requires Android 10 (API 29) or newer."
  abort "! Your device is currently running API $API_LEVEL."
}

abort_corrupted() {
  clear
  echo ""
  echo "! Installation Aborted"
  echo "! The PerfFusion package appears to be corrupted or incomplete."
  echo "! Required installation files were not found."
  echo ""
  abort "! Please re-download the module and try again."
}

abort_arch() {
  clear
  echo "! Installation Aborted"
  echo "! Unsupported CPU Architecture Detected"
  echo "! AstralOpt ships arm64 only, so PerfFusion requires arm64-v8a."
  abort "! Your device architecture: $ARCH"
}

echo ""
echo "              PerfFusion              "
echo ""
echo "- Installing PerfFusion (AZenith + AstralOpt + DexFusion)..."

[ "$API_LEVEL" -lt 29 ] && abort_api

mkdir -p "$MODULE_CONFIG" "$MODULE_CONFIG/debug" "$MODULE_CONFIG/API" "$MODULE_CONFIG/preload" "$MODULE_CONFIG/gamelist"
mkdir -p "$ASTRAL_CONFIG" "$MODPATH/system/bin"
[ -f "$MODULE_CONFIG/debug/fps_counter_alwayson" ] || echo false > "$MODULE_CONFIG/debug/fps_counter_alwayson"
[ -f "$MODULE_CONFIG/debug/explicit_fps_mthd" ] || echo use_default > "$MODULE_CONFIG/debug/explicit_fps_mthd"

unzip -o "$ZIPFILE" 'verify.sh' -d "$TMPDIR" >&2
[ ! -f "$TMPDIR/verify.sh" ] && abort_corrupted
# shellcheck source=verify.sh
. "$TMPDIR/verify.sh"

case $ARCH in
"arm64") ARCH_TMP="arm64-v8a" ;;
*) abort_arch ;;
esac

echo "- Extracting binaries for $ARCH_TMP..."
extract "$ZIPFILE" "libs/$ARCH_TMP/AstralOpt" "$TMPDIR"
extract "$ZIPFILE" "libs/$ARCH_TMP/sys.azenith-service" "$TMPDIR"
extract "$ZIPFILE" "libs/$ARCH_TMP/sys.azenith-profilesettings" "$TMPDIR"
extract "$ZIPFILE" "libs/$ARCH_TMP/sys.azenith-rianixiathermalcore" "$TMPDIR"
extract "$ZIPFILE" "libs/$ARCH_TMP/sys.azenith-appmonitoring" "$TMPDIR"
cp "$TMPDIR/libs/$ARCH_TMP/"* "$MODPATH/system/bin/"
rm -rf "$TMPDIR/libs"

echo "- Extracting module scripts..."
for f in service.sh post-fs-data.sh action.sh cleanup.sh uninstall.sh module.prop tune.conf; do
  extract "$ZIPFILE" "$f" "$MODPATH"
done
extract "$ZIPFILE" 'bin/dexfusion.sh' "$MODPATH"
cp "$MODPATH/module.prop" "$MODPATH/module.prop.orig"

if [ ! -f "$ASTRAL_CONFIG/tune.conf" ] && [ -f "$MODPATH/tune.conf" ]; then
  cp "$MODPATH/tune.conf" "$ASTRAL_CONFIG/tune.conf"
  echo "- Installed default AstralOpt tune.conf"
fi

if [ ! -f "$MODULE_CONFIG/gamelist/azenithApplist.json" ]; then
  extract "$ZIPFILE" 'azenithApplist.json' "$MODULE_CONFIG/gamelist"
fi

touch "$MODPATH/skip_mountify"

if [ -f "$HM_CONFIG" ]; then
    echo "- Hybrid Mount detected, configuring rules..."
    HM_BIN=""
    if [ -x "/data/adb/modules/hybrid_mount/hybrid-mount" ]; then
        HM_BIN="/data/adb/modules/hybrid_mount/hybrid-mount"
    elif command -v hybrid-mount >/dev/null 2>&1; then
        HM_BIN="hybrid-mount"
    fi
    if [ -n "$HM_BIN" ]; then
        $HM_BIN api config-patch --patch '{"rules":{"PerfFusion":{"default_mode":"ignore"}}}' --apply-runtime >/dev/null 2>&1
    fi
    if ! grep -q "\[rules\.PerfFusion\]" "$HM_CONFIG"; then
        {
            echo ""
            echo "[rules.PerfFusion]"
            echo 'default_mode = "ignore"'
        } >> "$HM_CONFIG"
    fi
fi

if [ "$KSU" = "true" ] || [ "$APATCH" = "true" ]; then
	touch "$MODPATH/skip_mount"
	manager_paths="/data/adb/ap/bin /data/adb/ksu/bin"
	BIN_PATH="/data/adb/modules/PerfFusion/system/bin"
	for dir in $manager_paths; do
		[ -d "$dir" ] && {
			ln -sf "$BIN_PATH/AstralOpt" "$dir/AstralOpt"
			ln -sf "$BIN_PATH/sys.azenith-service" "$dir/sys.azenith-service"
			ln -sf "$BIN_PATH/sys.azenith-service" "$dir/zx"
			ln -sf "$BIN_PATH/sys.azenith-profilesettings" "$dir/sys.azenith-profilesettings"
			ln -sf "$BIN_PATH/sys.azenith-appmonitoring" "$dir/sys.azenith-appmonitoring"
			ln -sf "$BIN_PATH/sys.azenith-rianixiathermalcore" "$dir/sys.azenith-rianixiathermalcore"
		}
	done
fi

extract "$ZIPFILE" 'AZenith.apk' "$MODPATH"

if _prepare_apk; then
    install_manager "$TMP_APK" "AZenith Manager"
    _cleanup_apk
fi

set_perm_recursive "$MODPATH/system/bin" 0 0 0755 0755
set_perm "$MODPATH/bin/dexfusion.sh" 0 0 0755 0755

echo "- PerfFusion has been installed"
echo "- Reboot, then open the manager from Action"
