#!/system/bin/sh
#
# PerfFusion service.sh - single supervisor.
# Owners (docs/user-decisions.md):
#   scheduling  -> AstralOpt
#   governor    -> AZenith (sys.azenith-profilesettings / service)
#   thermal     -> AZenith (sys.azenith-rianixiathermalcore, started by the service)
#   WebUI       -> AZenith manager APK
#   dexopt/JIT  -> DexFusion boost branch (bin/dexfusion.sh)
#
# Efficiency: this supervisor keeps no process alive. Every daemon is started
# exactly once and the AZenith service is exec'd last, so the shell is replaced
# instead of staying resident (no extra RAM/CPU after boot). There is no
# polling loop; the boot wait sleeps 5 s between checks.

readonly MODDIR="${0%/*}"
readonly BIN_MON="$MODDIR/system/bin/sys.azenith-appmonitoring"
readonly BIN_SVC="$MODDIR/system/bin/sys.azenith-service"
readonly CONFIG_DIR="/data/adb/.config/AZenith"
readonly CLEANUP_SCRIPT="${PERFFUSION_CLEANUP:-/data/adb/service.d/.perffusion_cleanup.sh}"

until [ "$(getprop sys.boot_completed)" = "1" ]; do
    sleep 5
done

# Boot completed with tweaks running -> confirmed good boot, reset 3-strike guard.
if [ ! -f "$MODDIR/safe_mode" ]; then
    echo "BOOTCOUNT=0" > "$MODDIR/count.sh"
fi

# Missing or failing daemons must not block the rest of the boot.
start_once() {
    [ -x "$1" ] || { log -t PerfFusion "skip, not executable: $1"; return 0; }
    "$@" || log -t PerfFusion "start failed: $*"
}

start_once "$BIN_SVC" --clearlogs
[ -f "$MODDIR/reboot" ] && rm -f "$MODDIR/reboot"

if [ ! -f "$CLEANUP_SCRIPT" ]; then
  mkdir -p "${CLEANUP_SCRIPT%/*}"
  cat "$MODDIR/cleanup.sh" > "$CLEANUP_SCRIPT"
  chmod +x "$CLEANUP_SCRIPT"
fi

# Persistent safe mode after 3 failed boots: start no tweaks until the user
# deletes /data/adb/modules/PerfFusion/safe_mode.
if [ -f "$MODDIR/safe_mode" ]; then
  echo "perffusion: safe mode active, tweaks not started"
  exit 0
fi

STATE=$(getprop sys.azenith.state)
{ [ -z "$STATE" ] || { [ "$STATE" = "running" ] && [ -z "$(/system/bin/toybox pidof sys.azenith-service)" ]; }; } && {
    setprop sys.azenith.state stopped
    setprop sys.azenith.service ""
}

start_once "$BIN_SVC" --setup-access
start_once "$BIN_MON"
# Scheduling owner (arm64 daemon; writes its own log to /data/adb/.config/AstralOpt)
start_once "$MODDIR/system/bin/AstralOpt"

# DexFusion boost, on by default. Disable with: touch $CONFIG_DIR/dexfusion_off
if [ ! -f "$CONFIG_DIR/dexfusion_off" ]; then
  "$MODDIR/bin/dexfusion.sh" on
fi

[ -x "$BIN_SVC" ] || { log -t PerfFusion "fatal: $BIN_SVC missing"; exit 1; }
exec "$BIN_SVC" --run
