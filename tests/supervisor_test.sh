#!/bin/sh
# Mock-based test for PerfFusion/service.sh - runs on any POSIX shell:
#   sh tests/supervisor_test.sh
# No device, no root, no writes outside a temp dir.

HERE=$(cd "$(dirname "$0")" && pwd)
SERVICE="$HERE/../service.sh"
TMP=$(mktemp -d) || exit 1
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

MOD="$TMP/mod"
LOG="$TMP/invocations"
export LOG

FAIL=0
ok()  { echo "ok   - $1"; }
bad() { echo "FAIL - $1"; FAIL=1; }

check() { # name expected actual
    if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (expected [$2], got [$3])"; fi
}
check_contains() { # name pattern
    if grep -q -- "$2" "$LOG"; then ok "$1"; else bad "$1 (missing [$2])"; fi
}
check_not_contains() { # name pattern
    if grep -q -- "$2" "$LOG"; then bad "$1 (unexpected [$2])"; else ok "$1"; fi
}

make_mock() { # path
    cat > "$1" <<'MOCK'
#!/bin/sh
echo "$(basename "$0") $*" >> "$LOG"
exit 0
MOCK
    chmod +x "$1"
}

setup() {
    rm -rf "$MOD" "$TMP/pathbin" "$TMP/cleanup-target.sh"
    mkdir -p "$MOD/bin" "$MOD/system/bin" "$TMP/pathbin"
    cp "$SERVICE" "$MOD/service.sh"
    printf '#!/system/bin/sh\n' > "$MOD/cleanup.sh"
    : > "$LOG"

    cat > "$TMP/pathbin/getprop" <<'MOCK'
#!/bin/sh
case "$1" in
    sys.boot_completed) echo 1 ;;
    *) echo "" ;;
esac
MOCK
    cat > "$TMP/pathbin/setprop" <<'MOCK'
#!/bin/sh
echo "setprop $*" >> "$LOG"
MOCK
    cat > "$TMP/pathbin/log" <<'MOCK'
#!/bin/sh
echo "log $*" >> "$LOG"
MOCK
    chmod +x "$TMP/pathbin/"*

    make_mock "$MOD/system/bin/sys.azenith-service"
    make_mock "$MOD/system/bin/sys.azenith-appmonitoring"
    make_mock "$MOD/system/bin/AstralOpt"
    make_mock "$MOD/bin/dexfusion.sh"
}

run() {
    PATH="$TMP/pathbin:$PATH" PERFFUSION_CLEANUP="$TMP/cleanup-target.sh" \
        sh "$MOD/service.sh" >/dev/null 2>&1
}

# --- 1: every owner starts once, then the service is exec'd ----------------
setup
run
check "starts appmonitoring once" 1 "$(grep -c '^sys.azenith-appmonitoring' "$LOG")"
check "starts AstralOpt once" 1 "$(grep -c '^AstralOpt' "$LOG")"
check "runs dexfusion once" 1 "$(grep -c '^dexfusion.sh on' "$LOG")"
check "execs the service last" "sys.azenith-service --run" "$(tail -n 1 "$LOG")"
check "resets the boot counter" "BOOTCOUNT=0" "$(cat "$MOD/count.sh" 2>/dev/null)"
check "installs cleanup script" yes "$([ -f "$TMP/cleanup-target.sh" ] && echo yes)"

# --- 2: safe mode starts no daemon ----------------------------------------
setup
: > "$MOD/safe_mode"
run
check_contains "safe mode clears logs" --clearlogs
check_not_contains "safe mode starts no daemon" '^AstralOpt'
check_not_contains "safe mode does not exec service" --run

# --- 3: missing daemon is skipped, service still runs ----------------------
setup
rm -f "$MOD/system/bin/AstralOpt"
run
check_contains "missing daemon is logged" 'skip, not executable: .*AstralOpt'
check "service still exec'd" "sys.azenith-service --run" "$(tail -n 1 "$LOG")"

# --- 4: failing daemon is logged, service still runs -----------------------
setup
cat > "$MOD/system/bin/AstralOpt" <<'MOCK'
#!/bin/sh
echo "AstralOpt fail" >> "$LOG"
exit 1
MOCK
chmod +x "$MOD/system/bin/AstralOpt"
run
check_contains "failed daemon is logged" 'start failed: .*AstralOpt'
check "service runs after a failed daemon" "sys.azenith-service --run" "$(tail -n 1 "$LOG")"

if [ "$FAIL" -eq 0 ]; then echo "PASS"; else echo "FAILED"; exit 1; fi
