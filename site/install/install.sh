#!/bin/sh
#
# Astra CLI one-line installer (Linux / macOS).
#
#   curl -fsSL https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/install.sh | sh
#
# Override the target directory with:
#   ASTRA_INSTALL_DIR=/opt/astra ./install.sh
set -eu

INSTALL_DIR="${ASTRA_INSTALL_DIR:-$HOME/.local/bin}"
REPO="${ASTRA_REPO:-kevenhu001-cyber/astra-code-v3}"

os="$(uname -s)"
arch="$(uname -m)"

case "$arch" in
  x86_64|amd64) target_arch="x86_64" ;;
  aarch64|arm64) target_arch="aarch64" ;;
  *)
    echo "error: unsupported architecture: $arch" >&2
    exit 1
    ;;
esac

case "$os" in
  Linux) target_os="unknown-linux-gnu" ;;
  Darwin) target_os="apple-darwin" ;;
  *)
    echo "error: unsupported OS: $os (use the Windows installer instead)" >&2
    exit 1
    ;;
esac

# Fetch latest release version from GitHub API
echo "Fetching latest release info..."
LATEST_URL="https://api.github.com/repos/$REPO/releases/latest"
TAG=$(curl -fsSL --retry 3 --connect-timeout 15 "$LATEST_URL" | sed -nE 's/.*"tag_name"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/p')
if [ -z "$TAG" ]; then
  echo "error: failed to fetch latest release version" >&2
  exit 1
fi
echo "Latest release: $TAG"

asset="astra-${TAG}-${target_arch}-${target_os}.tar.gz"
GH_URL="https://github.com/$REPO/releases/download/$TAG"
# GitHub serves release assets from release-assets.githubusercontent.com, which
# is intermittently unreachable from some networks (0-byte/truncated downloads).
# ghproxy.net fronts the same asset without that hop and is used as a fallback.
PROXY_URL="https://ghproxy.net/https://github.com/$REPO/releases/download/$TAG"

# Download with retries.
tmpdir="$(mktemp -d)"
trap "rm -rf \"\$tmpdir\"" EXIT HUP INT TERM

download_with_retry() {
  url="$1"
  out="$2"
  curl -fsSL --retry 4 --retry-delay 2 --retry-all-errors --connect-timeout 15 --max-time 300 "$url" -o "$out"
}

echo "Downloading $asset ..."
if download_with_retry "$GH_URL/$asset" "$tmpdir/$asset"; then
  echo "Downloaded from GitHub releases."
elif download_with_retry "$PROXY_URL/$asset" "$tmpdir/$asset"; then
  echo "Downloaded via proxy (ghproxy.net)."
else
  echo "error: failed to download $asset from all sources" >&2
  exit 1
fi

# Only trust checksums from the official GitHub release. Never install an
# unverified executable, even if the archive was obtained from a mirror.
if ! download_with_retry "$GH_URL/$asset.sha256" "$tmpdir/$asset.sha256"; then
  echo "error: unable to download the official SHA-256 checksum" >&2
  exit 1
fi
expected=$(awk 'NR == 1 {print $1}' "$tmpdir/$asset.sha256")
if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmpdir/$asset" | awk '{print $1}')
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$tmpdir/$asset" | awk '{print $1}')
else
  echo "error: sha256sum or shasum is required to verify the download" >&2
  exit 1
fi
if [ -z "$expected" ] || [ "$actual" != "$expected" ]; then
  echo "error: checksum verification failed for $asset" >&2
  exit 1
fi

tar -xzf "$tmpdir/$asset" -C "$tmpdir"
mkdir -p "$INSTALL_DIR"
install -m 0755 "$tmpdir/astra" "$INSTALL_DIR/astra"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    # Ensure at least a login-shell configuration exists on a fresh account.
    [ -f "$HOME/.profile" ] || touch "$HOME/.profile"
    for rc in "$HOME/.bashrc" "$HOME/.zshrc" "$HOME/.profile"; do
      [ -f "$rc" ] || continue
      grep -Fq "$INSTALL_DIR" "$rc" 2>/dev/null && continue
      printf "\n# added by astra installer\nexport PATH=\"%s:\$PATH\"\n" "$INSTALL_DIR" >> "$rc"
    done
    echo "Added $INSTALL_DIR to your shell config (new terminals will pick it up)."
    ;;
esac

# Make `astra` available in this installer process for verification.
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    export PATH="$INSTALL_DIR:$PATH"
    echo "Open a new terminal or add $INSTALL_DIR to PATH in your current shell."
    ;;
esac

"$INSTALL_DIR/astra" --version
echo "Astra installed: $INSTALL_DIR/astra"
