#!/system/bin/sh
#
# PerfFusion post-fs-data.sh
# Single-instance lock, daemon cleanup, and the shared 3-strike boot guard
# (AGENTS.md section 6). The original AZenith guard disabled the module on the
# second boot; PerfFusion enters persistent safe mode after 3 boots instead.
#

readonly MODDIR="${0%/*}"
readonly CONFIG_DIR="${AZENITH_CONFIG_DIR:-/data/adb/.config/AZenith}"
LOCK_FILE="${PERFFUSION_LOCK_FILE:-/dev/.perffusionSingleInstance}"
DEVICETREE_ROOT="${DEVICETREE_ROOT:-/proc/device-tree}"

if [ -f "$LOCK_FILE" ]; then
    exit 1
fi
touch "$LOCK_FILE"

BOOTCOUNT=0
[ -f "$MODDIR/count.sh" ] && . "$MODDIR/count.sh"

if [ -f "$MODDIR/safe_mode" ]; then
    # Persistent safe mode: freeze the count until the marker is deleted.
    :
else
    # Marker deleted (retry) or never set: start over after safe mode.
    [ "$BOOTCOUNT" -ge 3 ] && BOOTCOUNT=0
    BOOTCOUNT=$(( BOOTCOUNT + 1 ))
    [ "$BOOTCOUNT" -ge 3 ] && touch "$MODDIR/safe_mode"
fi
echo "BOOTCOUNT=$BOOTCOUNT" > "$MODDIR/count.sh"

# Conservative, read-only SoC detection (AGENTS.md section 5): hardware
# identifiers only, never a marketing model name; anything unrecognized is
# "unknown" so vendor-specific tweaks stay disabled. Writes no hardware node.
detect_device() {
    _platform=$(getprop ro.board.platform 2>/dev/null)
    [ -z "$_platform" ] && _platform=$(getprop ro.hardware 2>/dev/null)
    _manufacturer=$(getprop ro.soc.manufacturer 2>/dev/null)
    _compat=''
    if [ -r "$DEVICETREE_ROOT/compatible" ]; then
        _compat=$(tr '\0' '\n' < "$DEVICETREE_ROOT/compatible" | head -n 1)
    fi

    _family=unknown
    _confidence=none
    case "$_platform" in
        kona|lahaina|sm[0-9]*|msm*|sdm*|qcs*|qcm*) _family=qualcomm; _confidence=high ;;
        mt[0-9]*|mtk*) _family=mediatek; _confidence=high ;;
        exynos*) _family=samsung_exynos; _confidence=high ;;
        gs[0-9]*|zuma*|oriole*|raven*) _family=google_tensor; _confidence=high ;;
        ums*|uis*|sc[0-9]*) _family=unisoc; _confidence=high ;;
    esac
    if [ "$_family" = unknown ]; then
        case "$_manufacturer" in
            Qualcomm*|qualcomm*) _family=qualcomm; _confidence=medium ;;
            MediaTek*|Mediatek*|mediatek*) _family=mediatek; _confidence=medium ;;
            Samsung*|samsung*) _family=samsung_exynos; _confidence=medium ;;
            Google*|google*) _family=google_tensor; _confidence=medium ;;
            Unisoc*|unisoc*|Spreadtrum*|spreadtrum*) _family=unisoc; _confidence=medium ;;
        esac
    fi
    if [ "$_family" = unknown ] && [ -n "$_compat" ]; then
        case "$_compat" in
            qcom,*) _family=qualcomm; _confidence=low ;;
            mediatek,*) _family=mediatek; _confidence=low ;;
            samsung,*) _family=samsung_exynos; _confidence=low ;;
            google,*) _family=google_tensor; _confidence=low ;;
            sprd,*) _family=unisoc; _confidence=low ;;
        esac
    fi

    {
        echo "SOC_FAMILY=$_family"
        echo "SOC_CONFIDENCE=$_confidence"
        echo "SOC_EVIDENCE=platform=$_platform manufacturer=$_manufacturer compatible=$_compat"
    } > "$MODDIR/device.env"

    case "$_family" in
        mediatek) _soc_type=1 ;;
        qualcomm) _soc_type=2 ;;
        samsung_exynos) _soc_type=3 ;;
        unisoc) _soc_type=4 ;;
        google_tensor) _soc_type=5 ;;
        *) _soc_type=0 ;;
    esac
    if [ -x "$MODDIR/system/bin/sys.azenith-service" ]; then
        "$MODDIR/system/bin/sys.azenith-service" --config-set soc_type "$_soc_type" \
            || log -t PerfFusion "failed to save detected soc_type=$_soc_type; vendor profile selection may be stale"
    else
        log -t PerfFusion "service binary unavailable; detected soc_type not saved"
    fi
}
detect_device

if [ -f "$MODDIR/module.prop.orig" ]; then
    cp -f "$MODDIR/module.prop.orig" "$MODDIR/module.prop"
fi

for p in $(/system/bin/toybox pidof sys.azenith-service) \
         $(/system/bin/toybox pidof sys.azenith-appmonitoring) \
         $(/system/bin/toybox pidof sys.azenith-rianixiathermalcore) \
         $(/system/bin/toybox pidof AstralOpt); do
    kill -TERM "$p" 2>/dev/null
done

rm -f "$CONFIG_DIR/java.lock"
rm -f "$CONFIG_DIR/API/.lock"

exit 0
