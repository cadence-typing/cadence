#!/usr/bin/env bash
# End-to-end Lean 4 proof & calibration gate for Cadence v2 (`cargo tauten proofs`).
#
# Runs natively inside `ghcr.io/tauten-dev/tauten-lean:v2.1.0` (which pre-bundles
# Lean 4.35, Aeneas, and `/opt/tauten-machine`) or transparently delegates to
# Docker when invoked from a host without `/opt/tauten-machine`.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="${CADENCE_LEAN_IMAGE:-ghcr.io/tauten-dev/tauten-lean:v2.1.0}"

if [[ ! -d /opt/tauten-machine || ! -x "$(command -v lake || true)" ]]; then
  exec docker run --rm \
    -e HOST_UID="$(id -u)" \
    -e HOST_GID="$(id -g)" \
    -v "$ROOT:/workspace" \
    -w /workspace \
    "$IMAGE" \
    bash proofs/gate.sh "$@"
fi

echo "==> Building Lean 4 Calculus of Practice (Laws I-VI) + cadence-calc"
(cd "$ROOT/lean" && lake build)
if [[ -n "${HOST_UID:-}" && -n "${HOST_GID:-}" ]]; then
  chown -R "${HOST_UID}:${HOST_GID}" "$ROOT/lean/.lake"
fi

echo "==> Running Lean 4 axiom audit + TautenMachine.Calibrate (single-session)"
TMP_DIR="$(mktemp -d /tmp/cadence-proofs.XXXXXX)"
trap 'rm -rf "$TMP_DIR"' EXIT

cp -a "$ROOT/lean" "$TMP_DIR/lean"
cp -a "$ROOT/proofs" "$TMP_DIR/proofs"
rm -rf "$TMP_DIR/proofs/.lake"
if [[ -d /opt/tauten-machine/.lake/packages ]]; then
  mkdir -p "$TMP_DIR/proofs/.lake"
  ln -s /opt/tauten-machine/.lake/packages "$TMP_DIR/proofs/.lake/packages"
fi

(cd "$TMP_DIR/proofs" && lake build Audit)

echo "proofs/gate.sh: PASSED"
