#!/bin/sh
set -eu

REPO="cadence-typing/cadence"
INSTALL_ROOT="${HOME}/.local/lib/cadence"
BIN_DIR="${HOME}/.local/bin"

usage() {
  cat <<'EOF'
Install Cadence v2 for Linux x86_64 / WSL2.

Usage:
  sh install.sh              Install latest GitHub release
  sh install.sh --version v2.0.0
  sh install.sh --uninstall  Remove installed binary (keeps history & config)
EOF
}

VERSION=""
UNINSTALL=0
while [ $# -gt 0 ]; do
  case "$1" in
    --version)
      shift
      [ $# -gt 0 ] || { echo "cadence install: --version requires a tag" >&2; exit 2; }
      VERSION="$1"
      ;;
    --uninstall)
      UNINSTALL=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "cadence install: unknown argument: $1" >&2
      exit 2
      ;;
  esac
  shift
done

if [ "$UNINSTALL" -eq 1 ]; then
  rm -f "${BIN_DIR}/cadence"
  rm -rf "${INSTALL_ROOT}"
  echo "Removed cadence binary. Your config (~/.config/cadence/) and history (~/.local/share/cadence/) were kept."
  exit 0
fi

OS="$(uname -s)"
ARCH="$(uname -m)"
if [ "$OS" != "Linux" ] || [ "$ARCH" != "x86_64" ]; then
  echo "cadence install: prebuilt releases target Linux x86_64 (found ${OS}/${ARCH}); build from source with cargo build --release" >&2
  exit 1
fi

if [ -z "$VERSION" ]; then
  VERSION="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/^ *"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)"
  if [ -z "$VERSION" ]; then
    echo "cadence install: could not resolve latest release tag from GitHub" >&2
    exit 1
  fi
fi

VER_NO_V="${VERSION#v}"
BUNDLE="cadence-${VER_NO_V}-x86_64-unknown-linux-musl"
TARBALL="${BUNDLE}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading Cadence ${VERSION}..."
curl -fsSL "${BASE_URL}/${TARBALL}" -o "${TMP}/${TARBALL}"
curl -fsSL "${BASE_URL}/SHA256SUMS" -o "${TMP}/SHA256SUMS"

(cd "$TMP" && sha256sum --check --ignore-missing SHA256SUMS)
tar -xzf "${TMP}/${TARBALL}" -C "$TMP"

BIN_SRC="${TMP}/${BUNDLE}/cadence"
if [ ! -x "$BIN_SRC" ]; then
  echo "cadence install: expected executable at ${BIN_SRC}" >&2
  exit 1
fi

mkdir -p "${INSTALL_ROOT}/${VERSION}" "${BIN_DIR}"
cp "$BIN_SRC" "${INSTALL_ROOT}/${VERSION}/cadence"
chmod 755 "${INSTALL_ROOT}/${VERSION}/cadence"
ln -sfn "${INSTALL_ROOT}/${VERSION}/cadence" "${BIN_DIR}/cadence"

echo "Installed Cadence ${VERSION} -> ${BIN_DIR}/cadence"
echo "Run 'cadence' to start today's session."
