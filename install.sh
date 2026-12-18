#!/usr/bin/env bash
set -euo pipefail

REPO="${COSMIC_HUE_REPO:-ahmad-nashwan/cosmic-hue}"
INSTALL_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
SERVICE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"

case "$(uname -m)" in
    x86_64|amd64) ARCH="x86_64" ;;
    aarch64|arm64) ARCH="aarch64" ;;
    *)
        echo "Unsupported architecture: $(uname -m)" >&2
        exit 1
        ;;
esac

ARCHIVE="cosmic-hue-${ARCH}-linux.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/latest/download"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading cosmic-hue (${ARCH}) from ${REPO}..."
curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMP_DIR}/${ARCHIVE}"
curl -fsSL "${BASE_URL}/SHA256SUMS" -o "${TMP_DIR}/SHA256SUMS"

echo "Verifying checksum..."
grep "  ${ARCHIVE}\$" "${TMP_DIR}/SHA256SUMS" > "${TMP_DIR}/expected.sha256"
(cd "$TMP_DIR" && sha256sum -c expected.sha256)

tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "$TMP_DIR"

mkdir -p "$INSTALL_DIR"
install -m 755 "${TMP_DIR}/cosmic-hue" "${INSTALL_DIR}/cosmic-hue"
echo "Installed binary to ${INSTALL_DIR}/cosmic-hue"

mkdir -p "$SERVICE_DIR"
sed "s|%h/.cargo/bin/cosmic-hue|${INSTALL_DIR}/cosmic-hue|g" \
    "${TMP_DIR}/cosmic-hue.service" > "${SERVICE_DIR}/cosmic-hue.service"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload
    systemctl --user enable cosmic-hue.service
    systemctl --user restart cosmic-hue.service
    echo "Enabled and started systemd user service: cosmic-hue.service"
else
    echo "systemctl not found; start the watcher manually with: cosmic-hue watch"
fi

case ":$PATH:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
        echo ""
        echo "Note: ${INSTALL_DIR} is not in your PATH. Add this to your shell rc:"
        echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
        ;;
esac

echo ""
if "${INSTALL_DIR}/cosmic-hue" --help 2>/dev/null | grep -q "setup"; then
    if [ -r /dev/tty ] && [ -w /dev/tty ]; then
        printf "Set up terminal theming now? [y/N] " >/dev/tty
        read -r reply </dev/tty || reply=""
        case "$reply" in
            [yY]|[yY][eE][sS])
                "${INSTALL_DIR}/cosmic-hue" setup </dev/tty
                ;;
            *)
                echo "Skipped. Run 'cosmic-hue setup' anytime to enable terminal theming."
                ;;
        esac
    else
        echo "Run 'cosmic-hue setup' anytime to enable terminal theming."
    fi
else
    echo "Done! To theme your terminal too (optional, one-time setup):"
    echo "  COSMIC Terminal: View -> Settings -> Appearance -> Dark color scheme -> cosmic-hue"
    echo "  Ghostty (1.2+):  add 'theme = cosmic-hue' to ~/.config/ghostty/config"
    echo "  kitty:           add 'include cosmic-hue.conf' to ~/.config/kitty/kitty.conf"
fi

echo ""
echo "Run 'cosmic-hue config' anytime to customize accent, prompt, background, or targets."
