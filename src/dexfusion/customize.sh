#!/system/bin/sh

SOC=`getprop ro.soc.model`
MODVER=`grep_prop version $MODPATH/module.prop`
MODVERCODE=`grep_prop versionCode $MODPATH/module.prop`
ui_print "
╔═╦╗╔╦╗╔═╦═╦╦╦╦╗╔═╗
║╚╣║║║╚╣╚╣╔╣╔╣║╚╣═╣
╠╗║╚╝║║╠╗║╚╣║║║║║═╣
╚═╩══╩═╩═╩═╩╝╚╩═╩═╝
Credit : @modulegaming6969fps
"

unzip -o "$ZIPFILE" 'system/*' -d $MODPATH >&2
sleep 0.5
set_perm_recursive "$MODPATH/service.sh" 0 0 0755 0777 >/dev/null 2>&1 &