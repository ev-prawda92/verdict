#!/bin/sh
# Installs the latest verdict release for this computer (macOS or Linux).
#
#   curl -fsSL https://github.com/ev-prawda92/verdict/releases/latest/download/install.sh | sh
#
# Options (environment variables):
#   VERDICT_VERSION      a tag such as v0.3.0 (default: the latest release)
#   VERDICT_INSTALL_DIR  where to put the program (default: ~/.local/bin)
#   VERDICT_DOWNLOAD_BASE  a mirror holding the release files (default: GitHub)
#
# It only downloads verdict and checks its checksum. It does not change your Claude
# Code settings: run `verdict install-hook` afterwards for that.
set -eu

REPO="ev-prawda92/verdict"
VERSION="${VERDICT_VERSION:-latest}"
INSTALL_DIR="${VERDICT_INSTALL_DIR:-$HOME/.local/bin}"

fail() { echo "verdict install: $*" >&2; exit 1; }

case "$(uname -s)" in
  Darwin) os="apple-darwin" ;;
  Linux) os="unknown-linux-musl" ;;
  *) fail "this script supports macOS and Linux. On Windows, download verdict-x86_64-pc-windows-msvc.zip from https://github.com/$REPO/releases" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  arm64 | aarch64) arch="aarch64" ;;
  *) fail "no ready-built verdict for $(uname -m). Build it with: cargo install --git https://github.com/$REPO" ;;
esac
asset="verdict-$arch-$os.tar.gz"

if [ -n "${VERDICT_DOWNLOAD_BASE:-}" ]; then
  base="$VERDICT_DOWNLOAD_BASE"
elif [ "$VERSION" = "latest" ]; then
  base="https://github.com/$REPO/releases/latest/download"
else
  base="https://github.com/$REPO/releases/download/$VERSION"
fi

if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -q "$1" -O "$2"; }
else
  fail "needs curl or wget"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading $asset ($VERSION)..."
fetch "$base/$asset" "$tmp/$asset" || fail "could not download $base/$asset"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || fail "could not download the checksums"

expected="$(grep " $asset\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)"
[ -n "$expected" ] || fail "$asset is not listed in SHA256SUMS"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$tmp/$asset" | cut -d' ' -f1)"
else
  actual="$(shasum -a 256 "$tmp/$asset" | cut -d' ' -f1)"
fi
[ "$expected" = "$actual" ] || fail "checksum mismatch for $asset; nothing was installed"

tar xzf "$tmp/$asset" -C "$tmp"
mkdir -p "$INSTALL_DIR"
mv "$tmp/verdict" "$INSTALL_DIR/verdict"
chmod +x "$INSTALL_DIR/verdict"

echo "Installed $("$INSTALL_DIR/verdict" --version) to $INSTALL_DIR/verdict"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Note: $INSTALL_DIR is not on your PATH. Add it, e.g.: echo 'export PATH=\"$INSTALL_DIR:\$PATH\"' >> ~/.zshrc" ;;
esac
echo "Next, add verdict to Claude Code with: $INSTALL_DIR/verdict install-hook"
