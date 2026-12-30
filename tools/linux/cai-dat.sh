#!/bin/sh
# Cài VietWord cho người dùng hiện tại, hoặc gỡ với --go. Không cần quyền quản trị.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
share="${XDG_DATA_HOME:-$HOME/.local/share}"
app="$share/VietSoft/VietWord"
bin="$HOME/.local/bin"
entry="$share/applications/vn.vietsoft.vietword.desktop"
icon="$share/icons/hicolor/256x256/apps/vn.vietsoft.vietword.png"
programs="vietword vietsoft-mcp vietword-cli"

refresh() {
    if command -v update-desktop-database > /dev/null; then
        update-desktop-database "$share/applications" || true
    fi
}

if [ "${1:-}" = "--go" ]; then
    for p in $programs; do
        rm -f "$app/$p" "$bin/$p"
    done
    rm -f "$entry" "$icon"
    rmdir "$app" "$share/VietSoft" 2> /dev/null || true
    refresh
    echo "Đã gỡ VietWord. Cài đặt của bạn còn trong ~/.config/VietSoft."
    exit 0
fi

mkdir -p "$app" "$bin" "$(dirname "$entry")" "$(dirname "$icon")"
for p in $programs; do
    install -m 755 "$here/$p" "$app/$p"
    ln -sf "$app/$p" "$bin/$p"
done
install -m 644 "$here/vietword.png" "$icon"
sed "s|@BIN@|\"$app/vietword\"|" "$here/vn.vietsoft.vietword.desktop" > "$entry"
refresh
echo "Đã cài VietWord. Mở từ danh sách ứng dụng, hoặc gõ: $bin/vietword"
