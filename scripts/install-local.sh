#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"

mkdir -p "${BIN_DIR}" "${APP_DIR}"
cd "${ROOT_DIR}"

cargo build --release
install -Dm755 "${ROOT_DIR}/target/release/pinshot" "${BIN_DIR}/pinshot"

cat > "${APP_DIR}/pinshot.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Pinshot
Comment=Fast local screenshot, pin, annotation and OCR utility
Exec=${BIN_DIR}/pinshot capture --mode region --pin
Terminal=false
Categories=Graphics;Utility;
Keywords=screenshot;capture;ocr;pin;annotation;
DESKTOP

cat > "${APP_DIR}/pinshot-editor.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Pinshot Region Editor
Comment=Capture a region and open annotation editor
Exec=${BIN_DIR}/pinshot capture --mode region --edit
Terminal=false
Categories=Graphics;Utility;
Keywords=screenshot;capture;annotate;editor;
DESKTOP

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_DIR}" || true
fi

printf 'Installed %s\n' "${BIN_DIR}/pinshot"
printf 'Desktop entries written under %s\n' "${APP_DIR}"
