#!/system/bin/sh
# PerfFusion: same commands as DexFusion action.sh, but explicit on/off
# instead of toggling on the current debug.usejit value.
run() {
case "$1" in
    on|off) ;;
    *) echo "usage: dexfusion.sh on|off"; exit 1 ;;
esac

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
    setprop persist.sys.dexpreload.big_prime_cores 7 > /dev/null 2>&1
    setprop persist.sys.dexpreload.cpu_cores "4-7" > /dev/null 2>&1
    setprop persist.sys.dexpreload.other_cores "4-7" > /dev/null 2>&1
  	# Tweak
  	settings put global dexopt_enabled 1
  	device_config put runtime force_disable_pr_dexopt false
  	device_config put runtime dex2oat_resolve_startup_strings true
  	device_config put art_cloud com.android.art.flags.dexopt_secondary_isa_only_when_needed true
  	setprop debug.usejit true
  	setprop persist.sys.jit-mode int:jit > /dev/null 2>&1
  	setprop persist.sys.dalvik.hyperthreading true > /dev/null 2>&1
  	setprop persist.sys.dalvik.multithread true > /dev/null 2>&1
  	setprop persist.sys.multithreaded.dexlayout.enable true > /dev/null 2>&1
  	setprop persist.sys.multithreaded.dexloader.enable true > /dev/null 2>&1
  	setprop persist.sys.dex2oat.threads 4 > /dev/null 2>&1
  	setprop persist.sys.dexopt.aggressive_dex2oat.enable true > /dev/null 2>&1
  	setprop persist.sys.dex2oat.setupstage.boost.cpulist 7 > /dev/null 2>&1
  	setprop persist.sys.screenoff_dexopt false > /dev/null 2>&1
  	setprop persist.sys.dex2pro_enabled true > /dev/null 2>&1
  	setprop persist.sys.dex2pro_art_version 331113000 > /dev/null 2>&1
  	setprop persist.sys.dex2oat.lasttime false > /dev/null 2>&1
    setprop persist.sys.dex2oat.record true > /dev/null 2>&1
  	{
  	# Cek root
    if command -v su >/dev/null 2>&1; then
        echo "🔐 Root terdeteksi, menjalankan tweak..."
        # 1. dalvik.vm.background-dex2oat-threads
        O1=$(su -c "resetprop dalvik.vm.background-dex2oat-threads 4" 2>&1)
        S1=$?
        echo "$O1"
        [ $S1 -eq 0 ] && echo "✅ dalvik.vm.background-dex2oat-threads → OK" || echo "❌ dalvik.vm.background-dex2oat-threads → GAGAL"
        # 2. persist.vendor.powerhal.dex2oat_threads
        O2=$(su -c "resetprop persist.vendor.powerhal.dex2oat_threads 4" 2>&1)
        S2=$?
        echo "$O2"
        [ $S2 -eq 0 ] && echo "✅ persist.vendor.powerhal.dex2oat_threads → OK" || echo "❌ persist.vendor.powerhal.dex2oat_threads → GAGAL"
        # 3. dalvik.vm.dexopt.secondary
        O3=$(su -c "resetprop dalvik.vm.dexopt.secondary true" 2>&1)
        S3=$?
        echo "$O3"
        [ $S3 -eq 0 ] && echo "✅ dalvik.vm.dexopt.secondary → OK" || echo "❌ dalvik.vm.dexopt.secondary → GAGAL"
        # 4. dalvik.vm.useartservice
        O4=$(su -c "resetprop dalvik.vm.useartservice true" 2>&1)
        S4=$?
        echo "$O4"
        [ $S4 -eq 0 ] && echo "✅ dalvik.vm.useartservice → OK" || echo "❌ dalvik.vm.useartservice → GAGAL"
        # 5. dalvik.vm.usejit
        O5=$(su -c "resetprop dalvik.vm.usejit true" 2>&1)
        S5=$?
        echo "$O5"
        [ $S5 -eq 0 ] && echo "✅ dalvik.vm.usejit → OK" || echo "❌ dalvik.vm.usejit → GAGAL"
        # 6. ro.os_smartpanel_support_apploadext
        O6=$(su -c "resetprop ro.os_smartpanel_support_apploadext 1" 2>&1)
        S6=$?
        echo "$O6"
        [ $S6 -eq 0 ] && echo "✅ ro.os_smartpanel_support_apploadext → OK" || echo "❌ ro.os_smartpanel_support_apploadext → GAGAL"
        # 7. ro.product.trantabe.dexfix.support
        O7=$(su -c "resetprop ro.product.trantabe.dexfix.support 1" 2>&1)
        S7=$?
        echo "$O7"
        [ $S7 -eq 0 ] && echo "✅ ro.product.trantabe.dexfix.support → OK" || echo "❌ ro.product.trantabe.dexfix.support → GAGAL"
        # 8. ro.transsion.enable_gms_secondary_dex2oat
        O8=$(su -c "resetprop ro.transsion.enable_gms_secondary_dex2oat 1" 2>&1)
        S8=$?
        echo "$O8"
        [ $S8 -eq 0 ] && echo "✅ ro.transsion.enable_gms_secondary_dex2oat → OK" || echo "❌ ro.transsion.enable_gms_secondary_dex2oat → GAGAL"
        # 9. ro.transsion.feature.app_start_dexopt.support
        O9=$(su -c "resetprop ro.transsion.feature.app_start_dexopt.support true" 2>&1)
        S9=$?
        echo "$O9"
        [ $S9 -eq 0 ] && echo "✅ ro.transsion.feature.app_start_dexopt.support → OK" || echo "❌ ro.transsion.feature.app_start_dexopt.support → GAGAL"
        # 10. ro.transsion.feature.bg_dexopt_abort.support
        O10=$(su -c "resetprop ro.transsion.feature.bg_dexopt_abort.support true" 2>&1)
        S10=$?
        echo "$O10"
        [ $S10 -eq 0 ] && echo "✅ ro.transsion.feature.bg_dexopt_abort.support → OK" || echo "❌ ro.transsion.feature.bg_dexopt_abort.support → GAGAL"
        # 11. ro.transsion.feature.midnight_dexopt.support
        O11=$(su -c "resetprop ro.transsion.feature.midnight_dexopt.support true" 2>&1)
        S11=$?
        echo "$O11"
        [ $S11 -eq 0 ] && echo "✅ ro.transsion.feature.midnight_dexopt.support → OK" || echo "❌ ro.transsion.feature.midnight_dexopt.support → GAGAL"
        # 12. ro.transsion.feature.screen_off_dexopt.support
        O12=$(su -c "resetprop ro.transsion.feature.screen_off_dexopt.support true" 2>&1)
        S12=$?
        echo "$O12"
        [ $S12 -eq 0 ] && echo "✅ ro.transsion.feature.screen_off_dexopt.support → OK" || echo "❌ ro.transsion.feature.screen_off_dexopt.support → GAGAL"
        # 13. ro.transsion.feature.secondary_dex_dexopt.support
        O13=$(su -c "resetprop ro.transsion.feature.secondary_dex_dexopt.support true" 2>&1)
        S13=$?
        echo "$O13"
        [ $S13 -eq 0 ] && echo "✅ ro.transsion.feature.secondary_dex_dexopt.support → OK" || echo "❌ ro.transsion.feature.secondary_dex_dexopt.support → GAGAL"
        # 14. ro.vendor.dexopt_ext.support
        O14=$(su -c "resetprop ro.vendor.dexopt_ext.support true" 2>&1)
        S14=$?
        echo "$O14"
        [ $S14 -eq 0 ] && echo "✅ ro.vendor.dexopt_ext.support → OK" || echo "❌ ro.vendor.dexopt_ext.support → GAGAL"
        # 15. vendor.dalvik.vm.dex2oat-threads-ext
        O15=$(su -c "resetprop vendor.dalvik.vm.dex2oat-threads-ext 4" 2>&1)
        S15=$?
        echo "$O15"
        [ $S15 -eq 0 ] && echo "✅ vendor.dalvik.vm.dex2oat-threads-ext → OK" || echo "❌ vendor.dalvik.vm.dex2oat-threads-ext → GAGAL"
        # 16. dalvik.vm.dex2oat64.enabled
        O16=$(su -c "resetprop dalvik.vm.dex2oat64.enabled true" 2>&1)
        S16=$?
        echo "$O16"
        [ $S16 -eq 0 ] && echo "✅ dalvik.vm.dex2oat64.enabled → OK" || echo "❌ dalvik.vm.dex2oat64.enabled → GAGAL"
        # 17. persist.device_config.runtime.dex2oat_resolve_startup_strings
        O17=$(su -c "resetprop persist.device_config.runtime.dex2oat_resolve_startup_strings true" 2>&1)
        S17=$?
        echo "$O17"
        [ $S17 -eq 0 ] && echo "✅ persist.device_config.runtime.dex2oat_resolve_startup_strings → OK" || echo "❌ persist.device_config.runtime.dex2oat_resolve_startup_strings → GAGAL"
        # 18. ro.dex2oat64.install_enable 
        O18=$(su -c "resetprop ro.dex2oat64.install_enable true" 2>&1)
        S18=$?
        echo "$O18"
        [ $S18 -eq 0 ] && echo "✅ ro.dex2oat64.install_enable  → OK" || echo "❌ ro.dex2oat64.install_enable  → GAGAL"
    else
        echo "⚠️ Tidak ada akses root — semua resetprop dilewati..."
    fi
    } > /dev/null 2>&1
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
	cmd notification post -t "🎮@modulegaming6969fps" -i "@android:drawable/ic_menu_add" mytag "🔥Tweak Aktif" >/dev/null 2>&1
	am start -a AxManager.TOAST -e text "⚡Tweak Aktif" > /dev/null 2>&1
  	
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
  	# Special Auto
    setprop persist.sys.dexpreload.big_prime_cores "0" > /dev/null 2>&1
    setprop persist.sys.dexpreload.cpu_cores "0-0" > /dev/null 2>&1
    setprop persist.sys.dexpreload.other_cores "0-0" > /dev/null 2>&1
  	# Tweak
  	settings put global dexopt_enabled 0
  	device_config put runtime force_disable_pr_dexopt true
  	device_config put runtime dex2oat_resolve_startup_strings false
  	device_config put art_cloud com.android.art.flags.dexopt_secondary_isa_only_when_needed false
  	setprop debug.usejit false
  	setprop persist.sys.jit-mode int:aot > /dev/null 2>&1
  	setprop persist.sys.dalvik.hyperthreading false > /dev/null 2>&1
  	setprop persist.sys.dalvik.multithread false > /dev/null 2>&1
  	setprop persist.sys.multithreaded.dexlayout.enable false > /dev/null 2>&1
  	setprop persist.sys.multithreaded.dexloader.enable false > /dev/null 2>&1
  	setprop persist.sys.dex2oat.threads 0 > /dev/null 2>&1
  	setprop persist.sys.dexopt.aggressive_dex2oat.enable false > /dev/null 2>&1
  	setprop persist.sys.dex2oat.setupstage.boost.cpulist 0 > /dev/null 2>&1
  	setprop persist.sys.screenoff_dexopt true > /dev/null 2>&1
  	setprop persist.sys.dex2pro_enabled false > /dev/null 2>&1
  	setprop persist.sys.dex2pro_art_version "" > /dev/null 2>&1
  	setprop persist.sys.dex2oat.lasttime true > /dev/null 2>&1
    setprop persist.sys.dex2oat.record false > /dev/null 2>&1
  	{
  	# Cek root
    if command -v su >/dev/null 2>&1; then
        echo "🔐 Root terdeteksi, menjalankan tweak..."
        # 1. dalvik.vm.background-dex2oat-threads
        O1=$(su -c "resetprop dalvik.vm.background-dex2oat-threads 0" 2>&1)
        S1=$?
        echo "$O1"
        [ $S1 -eq 0 ] && echo "✅ dalvik.vm.background-dex2oat-threads → OK" || echo "❌ dalvik.vm.background-dex2oat-threads → GAGAL"
        # 2. persist.vendor.powerhal.dex2oat_threads
        O2=$(su -c "resetprop persist.vendor.powerhal.dex2oat_threads 0" 2>&1)
        S2=$?
        echo "$O2"
        [ $S2 -eq 0 ] && echo "✅ persist.vendor.powerhal.dex2oat_threads → OK" || echo "❌ persist.vendor.powerhal.dex2oat_threads → GAGAL"
        # 3. dalvik.vm.dexopt.secondary
        O3=$(su -c "resetprop dalvik.vm.dexopt.secondary false" 2>&1)
        S3=$?
        echo "$O3"
        [ $S3 -eq 0 ] && echo "✅ dalvik.vm.dexopt.secondary → OK" || echo "❌ dalvik.vm.dexopt.secondary → GAGAL"
        # 4. dalvik.vm.useartservice
        O4=$(su -c "resetprop dalvik.vm.useartservice false" 2>&1)
        S4=$?
        echo "$O4"
        [ $S4 -eq 0 ] && echo "✅ dalvik.vm.useartservice → OK" || echo "❌ dalvik.vm.useartservice → GAGAL"
        # 5. dalvik.vm.usejit
        O5=$(su -c "resetprop dalvik.vm.usejit false" 2>&1)
        S5=$?
        echo "$O5"
        [ $S5 -eq 0 ] && echo "✅ dalvik.vm.usejit → OK" || echo "❌ dalvik.vm.usejit → GAGAL"
        # 6. ro.os_smartpanel_support_apploadext
        O6=$(su -c "resetprop ro.os_smartpanel_support_apploadext 0" 2>&1)
        S6=$?
        echo "$O6"
        [ $S6 -eq 0 ] && echo "✅ ro.os_smartpanel_support_apploadext → OK" || echo "❌ ro.os_smartpanel_support_apploadext → GAGAL"
        # 7. ro.product.trantabe.dexfix.support
        O7=$(su -c "resetprop ro.product.trantabe.dexfix.support 0" 2>&1)
        S7=$?
        echo "$O7"
        [ $S7 -eq 0 ] && echo "✅ ro.product.trantabe.dexfix.support → OK" || echo "❌ ro.product.trantabe.dexfix.support → GAGAL"
        # 8. ro.transsion.enable_gms_secondary_dex2oat
        O8=$(su -c "resetprop ro.transsion.enable_gms_secondary_dex2oat 0" 2>&1)
        S8=$?
        echo "$O8"
        [ $S8 -eq 0 ] && echo "✅ ro.transsion.enable_gms_secondary_dex2oat → OK" || echo "❌ ro.transsion.enable_gms_secondary_dex2oat → GAGAL"
        # 9. ro.transsion.feature.app_start_dexopt.support
        O9=$(su -c "resetprop ro.transsion.feature.app_start_dexopt.support false" 2>&1)
        S9=$?
        echo "$O9"
        [ $S9 -eq 0 ] && echo "✅ ro.transsion.feature.app_start_dexopt.support → OK" || echo "❌ ro.transsion.feature.app_start_dexopt.support → GAGAL"
        # 10. ro.transsion.feature.bg_dexopt_abort.support
        O10=$(su -c "resetprop ro.transsion.feature.bg_dexopt_abort.support false" 2>&1)
        S10=$?
        echo "$O10"
        [ $S10 -eq 0 ] && echo "✅ ro.transsion.feature.bg_dexopt_abort.support → OK" || echo "❌ ro.transsion.feature.bg_dexopt_abort.support → GAGAL"
        # 11. ro.transsion.feature.midnight_dexopt.support
        O11=$(su -c "resetprop ro.transsion.feature.midnight_dexopt.support false" 2>&1)
        S11=$?
        echo "$O11"
        [ $S11 -eq 0 ] && echo "✅ ro.transsion.feature.midnight_dexopt.support → OK" || echo "❌ ro.transsion.feature.midnight_dexopt.support → GAGAL"
        # 12. ro.transsion.feature.screen_off_dexopt.support
        O12=$(su -c "resetprop ro.transsion.feature.screen_off_dexopt.support false" 2>&1)
        S12=$?
        echo "$O12"
        [ $S12 -eq 0 ] && echo "✅ ro.transsion.feature.screen_off_dexopt.support → OK" || echo "❌ ro.transsion.feature.screen_off_dexopt.support → GAGAL"
        # 13. ro.transsion.feature.secondary_dex_dexopt.support
        O13=$(su -c "resetprop ro.transsion.feature.secondary_dex_dexopt.support false" 2>&1)
        S13=$?
        echo "$O13"
        [ $S13 -eq 0 ] && echo "✅ ro.transsion.feature.secondary_dex_dexopt.support → OK" || echo "❌ ro.transsion.feature.secondary_dex_dexopt.support → GAGAL"
        # 14. ro.vendor.dexopt_ext.support
        O14=$(su -c "resetprop ro.vendor.dexopt_ext.support false" 2>&1)
        S14=$?
        echo "$O14"
        [ $S14 -eq 0 ] && echo "✅ ro.vendor.dexopt_ext.support → OK" || echo "❌ ro.vendor.dexopt_ext.support → GAGAL"
        # 15. vendor.dalvik.vm.dex2oat-threads-ext
        O15=$(su -c "resetprop vendor.dalvik.vm.dex2oat-threads-ext 0" 2>&1)
        S15=$?
        echo "$O15"
        [ $S15 -eq 0 ] && echo "✅ vendor.dalvik.vm.dex2oat-threads-ext → OK" || echo "❌ vendor.dalvik.vm.dex2oat-threads-ext → GAGAL"
        # 16. dalvik.vm.dex2oat64.enabled
        O16=$(su -c "resetprop dalvik.vm.dex2oat64.enabled false" 2>&1)
        S16=$?
        echo "$O16"
        [ $S16 -eq 0 ] && echo "✅ dalvik.vm.dex2oat64.enabled → OK" || echo "❌ dalvik.vm.dex2oat64.enabled → GAGAL"
        # 17. persist.device_config.runtime.dex2oat_resolve_startup_strings
        O17=$(su -c "resetprop persist.device_config.runtime.dex2oat_resolve_startup_strings false" 2>&1)
        S17=$?
        echo "$O17"
        [ $S17 -eq 0 ] && echo "✅ persist.device_config.runtime.dex2oat_resolve_startup_strings → OK" || echo "❌ persist.device_config.runtime.dex2oat_resolve_startup_strings → GAGAL"
        # 18. ro.dex2oat64.install_enable 
        O18=$(su -c "resetprop ro.dex2oat64.install_enable false" 2>&1)
        S18=$?
        echo "$O18"
        [ $S18 -eq 0 ] && echo "✅ ro.dex2oat64.install_enable  → OK" || echo "❌ ro.dex2oat64.install_enable  → GAGAL"
    else
        echo "⚠️ Tidak ada akses root — semua resetprop dilewati..."
    fi
    } > /dev/null 2>&1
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
  	cmd notification post -t "🎮@modulegaming6969fps" -i "@android:drawable/ic_menu_add" mytag "🔥Tweak Nonaktif" >/dev/null 2>&1
	am start -a AxManager.TOAST -e text "⚡Tweak Nonaktif" > /dev/null 2>&1
fi
}
run "$1"