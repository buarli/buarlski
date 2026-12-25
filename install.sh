#!/bin/sh
# Install prebuilt buarlski binaries (web app + native desktop app) from GitHub releases.
#
# Usage: sh install.sh [--version TAG] [--dir DIR] [--lib-dir DIR] [--repo OWNER/REPO]
#
# Environment variables: BUARLSKI_VERSION, BUARLSKI_INSTALL_DIR, BUARLSKI_LIB_DIR, BUARLSKI_REPO
set -eu

REPO="${BUARLSKI_REPO:-buarli/buarlski}"
VERSION="${BUARLSKI_VERSION:-latest}"
INSTALL_DIR="${BUARLSKI_INSTALL_DIR:-$HOME/.local/bin}"
LIB_DIR="${BUARLSKI_LIB_DIR:-$(dirname "$INSTALL_DIR")/lib/buarlski}"

say() { printf '%s\n' "$*"; }
die() { printf 'buarlski-install: %s\n' "$*" >&2; exit 1; }

usage() {
  cat <<'EOF'
usage: install.sh [options]
  --version TAG      Release tag to install, e.g. v0.3.0 (default: latest)
  --dir DIR          Directory for the buarlski and buarlski-desktop binaries (default: $HOME/.local/bin)
  --lib-dir DIR      Directory for the desktop renderer library (default: <parent of --dir>/lib/buarlski)
  --repo OWNER/REPO  GitHub repository (default: buarli/buarlski)
  -h, --help         Show this help

Environment: BUARLSKI_VERSION, BUARLSKI_INSTALL_DIR, BUARLSKI_LIB_DIR, BUARLSKI_REPO
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --version) [ $# -ge 2 ] || die "--version needs a value"; VERSION=$2; shift 2 ;;
    --version=*) VERSION=${1#*=}; shift ;;
    --dir) [ $# -ge 2 ] || die "--dir needs a value"; INSTALL_DIR=$2; shift 2 ;;
    --dir=*) INSTALL_DIR=${1#*=}; shift ;;
    --lib-dir) [ $# -ge 2 ] || die "--lib-dir needs a value"; LIB_DIR=$2; shift 2 ;;
    --lib-dir=*) LIB_DIR=${1#*=}; shift ;;
    --repo) [ $# -ge 2 ] || die "--repo needs a value"; REPO=$2; shift 2 ;;
    --repo=*) REPO=${1#*=}; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown option: $1 (try --help)" ;;
  esac
done

say_os=$(uname -s)
say_arch=$(uname -m)
[ "$say_os" = "Linux" ] || die "prebuilt binaries are published for Linux only; build from source with Blood instead (see README)"
case "$say_arch" in
  x86_64|amd64) say_arch=x86_64 ;;
  aarch64|arm64) say_arch=arm64 ;;
  *) die "no prebuilt binary for Linux/$say_arch; build from source with Blood instead (see README)" ;;
esac

command -v curl >/dev/null 2>&1 || die "curl is required"
command -v tar >/dev/null 2>&1 || die "tar is required"

if [ "$VERSION" = "latest" ]; then
  TAG=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" | sed 's|.*/tag/||')
  [ -n "$TAG" ] && [ "$TAG" != "latest" ] || die "could not find the latest release of $REPO"
else
  TAG=$VERSION
  case "$TAG" in v*) ;; *) TAG="v$TAG" ;; esac
fi

ASSET="buarlski-$TAG-linux-$say_arch.tar.gz"
BASE="https://github.com/$REPO/releases/download/$TAG"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

say "Downloading $ASSET"
curl -fsSL "$BASE/$ASSET" -o "$TMP/$ASSET" || die "could not download $BASE/$ASSET"
curl -fsSL "$BASE/SHA256SUMS.txt" -o "$TMP/SHA256SUMS.txt" || die "could not download $BASE/SHA256SUMS.txt"

expected=$(awk -v file="$ASSET" '$2 == file { print $1; exit }' "$TMP/SHA256SUMS.txt")
[ -n "$expected" ] || die "SHA256SUMS.txt has no entry for $ASSET"
if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$TMP/$ASSET" | awk '{ print $1 }')
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$TMP/$ASSET" | awk '{ print $1 }')
else
  die "need sha256sum or shasum to verify the download"
fi
[ "$actual" = "$expected" ] || die "checksum mismatch for $ASSET"
say "Checksum verified"

mkdir -p "$TMP/unpack"
tar -xzf "$TMP/$ASSET" -C "$TMP/unpack"
BIN=$(find "$TMP/unpack" -type f -name buarlski | head -n 1)
[ -n "$BIN" ] || die "archive did not contain a buarlski binary"

mkdir -p "$INSTALL_DIR"
cp "$BIN" "$INSTALL_DIR/buarlski.tmp.$$"
chmod 755 "$INSTALL_DIR/buarlski.tmp.$$"
mv -f "$INSTALL_DIR/buarlski.tmp.$$" "$INSTALL_DIR/buarlski"
say "Installed $INSTALL_DIR/buarlski ($TAG)"

DESKTOP=$(find "$TMP/unpack" -type f -name buarlski-desktop | head -n 1)
WGPU_LIB=$(find "$TMP/unpack" -type f -name libwgpu_native.so | head -n 1)
if [ -n "$DESKTOP" ] && [ -n "$WGPU_LIB" ]; then
  mkdir -p "$INSTALL_DIR" "$LIB_DIR"
  cp "$DESKTOP" "$INSTALL_DIR/buarlski-desktop.tmp.$$"
  chmod 755 "$INSTALL_DIR/buarlski-desktop.tmp.$$"
  mv -f "$INSTALL_DIR/buarlski-desktop.tmp.$$" "$INSTALL_DIR/buarlski-desktop"
  cp "$WGPU_LIB" "$LIB_DIR/libwgpu_native.so.tmp.$$"
  chmod 644 "$LIB_DIR/libwgpu_native.so.tmp.$$"
  mv -f "$LIB_DIR/libwgpu_native.so.tmp.$$" "$LIB_DIR/libwgpu_native.so"
  say "Installed $INSTALL_DIR/buarlski-desktop (renderer library in $LIB_DIR)"
else
  say "Note: this release does not include the desktop app; installed the web app only"
fi

case ":$PATH:" in
  *":$INSTALL_DIR:"*)
    say "Run 'buarlski' and open http://127.0.0.1:8787, or run 'buarlski-desktop' for the native window" ;;
  *)
    say "Note: $INSTALL_DIR is not on your PATH yet. Run:"
    say "  $INSTALL_DIR/buarlski"
    if [ -n "$DESKTOP" ] && [ -n "$WGPU_LIB" ]; then say "  $INSTALL_DIR/buarlski-desktop"; fi ;;
esac
