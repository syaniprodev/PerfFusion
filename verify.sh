#
# PerfFusion verify.sh - defines extract() for customize.sh.
# Base: AZenith verify.sh (Apache-2.0), checksum step removed because this
# tree is not packaged with .sha256 side files.
#

TMPDIR_FOR_VERIFY="$TMPDIR/.vunzip"
mkdir -p "$TMPDIR_FOR_VERIFY"

abort_verify() {
    clear
    ui_print "! $1"
    abort "! Installation aborted. The module may be corrupted."
}

# extract <zip> <file> <target dir>
extract() {
    zip=$1
    file=$2
    dir=$3

    unzip -o "$zip" "$file" -d "$dir" >&2
    [ -e "$dir/$file" ] || abort_verify "$file does not exist"
    ui_print "- Extracted $file" >&1
}
