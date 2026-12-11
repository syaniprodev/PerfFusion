#!/system/bin/sh
# PerfFusion: same commands as DexFusion action.sh, but explicit on/off
# instead of toggling on the current debug.usejit value.
#
# Ledger (AGENTS.md section 6): `on` records every managed resource's original
# value once, before the first write. `off` restores only from that ledger and
# only while the current value still equals the value this script applied - it
# never writes guessed defaults. Conflicting values are reported and left alone.
# shortcut: no cross-process lock; a boot `on` racing a manager `off` can at
# worst leave a resource as a reported conflict, never cause a wrong write.

MODDIR="${MODDIR:-${0%/*}/..}"
STATE_DIR="$MODDIR/state"
LEDGER="$STATE_DIR/dexfusion.ledger"

# Managed resources in apply order: kind|key|value
#   prop, rprop    property (rprop is written through su+resetprop, as the
#                  source module did); key = property name
#   settings       key = <namespace>/<name>, written with settings put
#   device_config  key = <namespace>/<name>, written with device_config put
MANAGED='
prop|persist.sys.dexpreload.big_prime_cores|7
prop|persist.sys.dexpreload.cpu_cores|4-7
prop|persist.sys.dexpreload.other_cores|4-7
settings|global/dexopt_enabled|1
device_config|runtime/force_disable_pr_dexopt|false
device_config|runtime/dex2oat_resolve_startup_strings|true
device_config|art_cloud/com.android.art.flags.dexopt_secondary_isa_only_when_needed|true
prop|debug.usejit|true
prop|persist.sys.jit-mode|int:jit
prop|persist.sys.dalvik.hyperthreading|true
prop|persist.sys.dalvik.multithread|true
prop|persist.sys.multithreaded.dexlayout.enable|true
prop|persist.sys.multithreaded.dexloader.enable|true
prop|persist.sys.dex2oat.threads|4
prop|persist.sys.dexopt.aggressive_dex2oat.enable|true
prop|persist.sys.dex2oat.setupstage.boost.cpulist|7
prop|persist.sys.screenoff_dexopt|false
prop|persist.sys.dex2pro_enabled|true
prop|persist.sys.dex2pro_art_version|331113000
prop|persist.sys.dex2oat.lasttime|false
prop|persist.sys.dex2oat.record|true
rprop|dalvik.vm.background-dex2oat-threads|4
rprop|persist.vendor.powerhal.dex2oat_threads|4
rprop|dalvik.vm.dexopt.secondary|true
rprop|dalvik.vm.useartservice|true
rprop|dalvik.vm.usejit|true
rprop|ro.os_smartpanel_support_apploadext|1
rprop|ro.product.trantabe.dexfix.support|1
rprop|ro.transsion.enable_gms_secondary_dex2oat|1
rprop|ro.transsion.feature.app_start_dexopt.support|true
rprop|ro.transsion.feature.bg_dexopt_abort.support|true
rprop|ro.transsion.feature.midnight_dexopt.support|true
rprop|ro.transsion.feature.screen_off_dexopt.support|true
rprop|ro.transsion.feature.secondary_dex_dexopt.support|true
rprop|ro.vendor.dexopt_ext.support|true
rprop|vendor.dalvik.vm.dex2oat-threads-ext|4
rprop|dalvik.vm.dex2oat64.enabled|true
rprop|persist.device_config.runtime.dex2oat_resolve_startup_strings|true
rprop|ro.dex2oat64.install_enable|true
'

read_value() { # kind key -> current value (a property: empty means unset)
    case "$1" in
        settings) settings get "${2%%/*}" "${2#*/}" 2>/dev/null ;;
        device_config) device_config get "${2%%/*}" "${2#*/}" 2>/dev/null ;;
        *) getprop "$2" 2>/dev/null ;;
    esac
}

norm() { # kind value - for properties an empty value means "unset"
    if [ "$1" = prop ] && [ -z "$2" ]; then printf '<unset>'; else printf '%s' "$2"; fi
}

ledger_has() { # kind key
    [ -f "$LEDGER" ] && grep -qF -- "$1|$2|" "$LEDGER"
}

capture_once() { # kind key applied
    # Record the original before the first write; a later `on` must never
    # replace it with a value this script already applied.
    ledger_has "$1" "$2" && return 0
    _co_orig=$(norm "$1" "$(read_value "$1" "$2")")
    mkdir -p "$STATE_DIR"
    [ -f "$LEDGER" ] || printf '# PerfFusion dexfusion ledger - device=%s kernel=%s\n' \
        "$(getprop ro.build.fingerprint)" "$(uname -r)" > "$LEDGER"
    printf '%s|%s|%s|%s\n' "$1" "$2" "$_co_orig" "$3" >> "$LEDGER"
}

write_one() { # kind key value
    case "$1" in
        prop) setprop "$2" "$3" ;;
        rprop)
            if command -v su >/dev/null 2>&1; then
                su -c "resetprop $2 $3"
            else
                resetprop "$2" "$3"
            fi ;;
        settings) settings put "${2%%/*}" "${2#*/}" "$3" ;;
        device_config) device_config put "${2%%/*}" "${2#*/}" "$3" ;;
    esac
}

apply_one() { # kind key value
    _ap_kind=$1
    case "$_ap_kind" in rprop) _ap_lkind=prop ;; *) _ap_lkind=$_ap_kind ;; esac
    capture_once "$_ap_lkind" "$2" "$(norm "$_ap_lkind" "$3")"
    write_one "$_ap_kind" "$2" "$3"
}

restore_one() { # kind key original
    case "$1" in
        settings)
            if [ "$3" = null ]; then settings delete "${2%%/*}" "${2#*/}"
            else settings put "${2%%/*}" "${2#*/}" "$3"; fi ;;
        device_config)
            if [ "$3" = null ]; then device_config delete "${2%%/*}" "${2#*/}"
            else device_config put "${2%%/*}" "${2#*/}" "$3"; fi ;;
        *)
            if [ "$3" = '<unset>' ]; then
                case "$2" in
                    persist.*) resetprop -p --delete "$2" ;;
                    *) resetprop --delete "$2" ;;
                esac
            elif command -v resetprop >/dev/null 2>&1; then
                resetprop "$2" "$3"
            else
                setprop "$2" "$3"
            fi ;;
    esac
}

restore_all() {
    if [ ! -f "$LEDGER" ]; then
        echo "ℹ️ Tidak ada ledger: tidak ada yang dipulihkan (jalankan 'on' dulu)."
        return 0
    fi
    _ra_tmp="$LEDGER.tmp.$$"
    : > "$_ra_tmp"
    _ra_restored=0
    _ra_kept=0
    while IFS='|' read -r _ra_kind _ra_key _ra_orig _ra_applied; do
        case "$_ra_kind" in ''|'#'*) continue ;; esac
        _ra_cur=$(norm "$_ra_kind" "$(read_value "$_ra_kind" "$_ra_key")")
        if [ "$_ra_cur" = "$_ra_orig" ]; then
            # Already back at the original (e.g. rebooted before `off`).
            _ra_restored=$((_ra_restored + 1))
            continue
        fi
        if [ "$_ra_cur" != "$_ra_applied" ]; then
            echo "⚠️ Konflik: $_ra_key='$_ra_cur', bukan '$_ra_applied' - dibiarkan."
            printf '%s|%s|%s|%s\n' "$_ra_kind" "$_ra_key" "$_ra_orig" "$_ra_applied" >> "$_ra_tmp"
            _ra_kept=$((_ra_kept + 1))
            continue
        fi
        if restore_one "$_ra_kind" "$_ra_key" "$_ra_orig"; then
            _ra_restored=$((_ra_restored + 1))
        else
            echo "⚠️ Gagal memulihkan: $_ra_key - dibiarkan."
            printf '%s|%s|%s|%s\n' "$_ra_kind" "$_ra_key" "$_ra_orig" "$_ra_applied" >> "$_ra_tmp"
            _ra_kept=$((_ra_kept + 1))
        fi
    done < "$LEDGER"
    if [ -s "$_ra_tmp" ]; then
        {
            printf '# PerfFusion dexfusion ledger - device=%s kernel=%s\n' \
                "$(getprop ro.build.fingerprint)" "$(uname -r)"
            cat "$_ra_tmp"
        } > "$LEDGER.new.$$" && mv "$LEDGER.new.$$" "$LEDGER"
    else
        rm -f "$LEDGER"
    fi
    rm -f "$_ra_tmp"
    echo "🔥Dipulihkan: $_ra_restored, dibiarkan: $_ra_kept"
}

show_status() { # <Aktif|Nonaktif>
    echo "🔥Cek Tweak Settings Command : settings list global | grep dexopt"
    settings list global | grep dexopt
    echo "__________________________________________"
    echo "__________________________________________"
    echo "🔥Cek Tweak Setprop"
    getprop | grep debug.usejit
    getprop | grep persist.sys.dexpreload.big_prime_cores
    getprop | grep persist.sys.dexpreload.cpu_cores
    getprop | grep persist.sys.dexpreload.other_cores
    getprop | grep persist.sys.jit-mode
    getprop | grep persist.sys.dalvik.hyperthreading
    getprop | grep persist.sys.dalvik.multithread
    getprop | grep persist.sys.multithreaded.dexlayout.enable
    getprop | grep persist.sys.multithreaded.dexloader.enable
    getprop | grep persist.sys.dex2oat.threads
    getprop | grep persist.sys.dexopt.aggressive_dex2oat.enable
    getprop | grep persist.sys.dex2oat.setupstage.boost.cpulist
    getprop | grep persist.sys.screenoff_dexopt
    getprop | grep persist.sys.dex2pro_enabled
    getprop | grep persist.sys.dex2pro_art_version
    getprop | grep persist.vendor.powerhal.dex2oat_threads
    getprop | grep dalvik.vm.background-dex2oat-threads
    getprop | grep dalvik.vm.dexopt.secondary
    getprop | grep dalvik.vm.useartservice
    getprop | grep dalvik.vm.usejit
    getprop | grep ro.os_smartpanel_support_apploadext
    getprop | grep ro.product.trantabe.dexfix.support
    getprop | grep ro.transsion.enable_gms_secondary_dex2oat
    getprop | grep ro.transsion.feature.app_start_dexopt.support
    getprop | grep ro.transsion.feature.bg_dexopt_abort.support
    getprop | grep ro.transsion.feature.midnight_dexopt.support
    getprop | grep ro.transsion.feature.screen_off_dexopt.support
    getprop | grep ro.transsion.feature.secondary_dex_dexopt.support
    getprop | grep ro.vendor.dexopt_ext.support
    getprop | grep vendor.dalvik.vm.dex2oat-threads-ext
    getprop | grep persist.sys.dex2oat.lasttime
    getprop | grep persist.sys.dex2oat.record
    getprop | grep dalvik.vm.dex2oat64.enabled
    getprop | grep persist.device_config.runtime.dex2oat_resolve_startup_strings
    getprop | grep ro.dex2oat64.install_enable
    echo "__________________________________________"
    echo "__________________________________________"
    echo "🔥Cek Tweak Configurasi"
    device_config list runtime | grep force_disable_pr_dexopt
    device_config list runtime | grep dex2oat_resolve_startup_strings
    device_config list art_cloud | grep com.android.art.flags.dexopt_secondary_isa_only_when_needed
    echo "__________________________________________"
    echo "__________________________________________"
    cmd notification post -t "🎮@modulegaming6969fps" -i "@android:drawable/ic_menu_add" mytag "🔥Tweak $1" >/dev/null 2>&1
    am start -a AxManager.TOAST -e text "⚡Tweak $1" > /dev/null 2>&1
}

run() {
case "$1" in
    on|off) ;;
    *) echo "usage: dexfusion.sh on|off"; exit 1 ;;
esac

# Persistent choice: service.sh skips DexFusion at boot while this marker exists.
OFF_MARKER="${AZENITH_CONFIG_DIR:-/data/adb/.config/AZenith}/dexfusion_off"
if [ "$1" = "on" ]; then
    rm -f "$OFF_MARKER" || { echo "Gagal menghapus marker DexFusion: $OFF_MARKER" >&2; return 1; }
else
    mkdir -p "${OFF_MARKER%/*}" && : > "$OFF_MARKER" || {
        echo "Gagal menyimpan pilihan OFF DexFusion: $OFF_MARKER" >&2
        return 1
    }
fi

if [ "$1" = "on" ]; then
    echo "✅Mengaktifkan Boost Dex2oat, Dexopt, Dexpreload, Dex Layout, Dexloader & Jit"
    echo "__________________________________________"
    echo "__________________________________________"
    echo "Subscribe @modulegaming6969fps & Membership Klik Join Di Sebelah Tombol Subscribe"
    echo "╔═╦╗╔╦╗╔═╦═╦╦╦╦╗╔═╗"
    echo "║╚╣║║║╚╣╚╣╔╣╔╣║╚╣═╣"
    echo "╠╗║╚╝║║╠╗║╚╣║║║║║═╣"
    echo "╚═╩══╩═╩═╩═╩╝╚╩═╩═╝"
    echo "Membership Permanen? Chat Me t.me/modulegimang6969fps"
    echo "__________________________________________"
    echo "__________________________________________"
    printf '%s\n' "$MANAGED" | while IFS='|' read -r _m_kind _m_key _m_val; do
        [ -n "$_m_kind" ] || continue
        apply_one "$_m_kind" "$_m_key" "$_m_val"
    done
    show_status "Aktif"
else
    echo "✅Menonaktifkan Boost Boost Dex2oat, Dexopt, Dexpreload, Dex Layout, Dexloader & Jit"
    echo "__________________________________________"
    echo "__________________________________________"
    echo "Subscribe @modulegaming6969fps & Membership Klik Join Di Sebelah Tombol Subscribe"
    echo "╔═╦╗╔╦╗╔═╦═╦╦╦╦╗╔═╗"
    echo "║╚╣║║║╚╣╚╣╔╣╔╣║╚╣═╣"
    echo "╠╗║╚╝║║╠╗║╚╣║║║║║═╣"
    echo "╚═╩══╩═╩═╩═╩╝╚╩═╩═╝"
    echo "Membership Permanen? Chat Me t.me/modulegimang6969fps"
    echo "__________________________________________"
    echo "__________________________________________"
    restore_all
    show_status "Nonaktif"
fi
}
run "$1"
