#!/bin/sh
# clifi installer — downloads a prebuilt binary from GitHub Releases.
# Usage: curl -fsSL https://raw.githubusercontent.com/vedantnimbarte/clifi/main/install.sh | sh
set -eu

REPO="vedantnimbarte/clifi"
BIN="clifi"
# Install to ~/.local/bin (no sudo). Override with CLIFI_INSTALL_DIR.
INSTALL_DIR="${CLIFI_INSTALL_DIR:-$HOME/.local/bin}"

os="$(uname -s)"
arch="$(uname -m)"
case "$os-$arch" in
  Linux-x86_64)          target="x86_64-unknown-linux-musl" ;;
  Darwin-x86_64)         target="x86_64-apple-darwin" ;;
  Darwin-arm64|Darwin-aarch64) target="aarch64-apple-darwin" ;;
  *) echo "clifi: no prebuilt binary for $os-$arch. Build from source: cargo install --git https://github.com/$REPO" >&2; exit 1 ;;
esac

# Resolve the tag to install (default: latest release).
tag="${CLIFI_VERSION:-$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | grep -m1 '"tag_name"' | cut -d'"' -f4)}"
[ -n "$tag" ] || { echo "clifi: could not determine latest release. Set CLIFI_VERSION." >&2; exit 1; }

url="https://github.com/$REPO/releases/download/$tag/$BIN-$target.tar.gz"
echo "clifi: downloading $tag ($target)..."

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fSL "$url" | tar -xz -C "$tmp"

mkdir -p "$INSTALL_DIR"
install -m 755 "$tmp/$BIN" "$INSTALL_DIR/$BIN"
echo "clifi: installed to $INSTALL_DIR/$BIN"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "clifi: add $INSTALL_DIR to your PATH, e.g. echo 'export PATH=\"$INSTALL_DIR:\$PATH\"' >> ~/.profile" ;;
esac
