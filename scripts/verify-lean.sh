#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LEAN_DIR="$ROOT/lean"
IMAGE="${CADENCE_LEAN_IMAGE:-ghcr.io/tauten-dev/proofs-toolchain:lean-4.35.0-aeneas-c5eb4a2-charon-8cae8fd}"

run_lean() {
  if command -v lake >/dev/null 2>&1; then
    (cd "$LEAN_DIR" && "$@")
  else
    docker run --rm \
      -u "$(id -u):$(id -g)" \
      -e HOME=/tmp \
      -v "$LEAN_DIR:/work" \
      -w /work \
      "$IMAGE" \
      "$@"
  fi
}

echo "==> Building Lean 4 Calculus of Practice (Laws I-VI) + cadence-calc"
run_lean lake build

echo "==> Auditing axioms (zero sorry, standard Lean axioms only)"
AUDIT_OUT="$(run_lean lake env lean Calculus/Axioms.lean 2>&1)"
echo "$AUDIT_OUT"

python3 - "$AUDIT_OUT" <<'PY'
import re, sys

text = sys.argv[1]
allowed = {"propext", "Classical.choice", "Quot.sound"}
lines = [l.strip() for l in text.splitlines() if l.strip()]
checked = 0
errors = []

for line in lines:
    if "sorry" in line.lower():
        errors.append(f"sorry detected: {line}")
    m = re.match(r"^'([^']+)' depends on axioms: \[(.*)\]$", line)
    if m:
        checked += 1
        thm, raw = m.group(1), m.group(2).strip()
        if raw:
            axs = {a.strip() for a in raw.split(",") if a.strip()}
            bad = axs - allowed
            if bad:
                errors.append(f"{thm} uses forbidden axioms: {sorted(bad)}")
    elif "does not depend on any axioms" in line:
        checked += 1

if checked < 40:
    errors.append(f"expected >= 40 audited theorems, saw {checked}")

if errors:
    print("AXIOM AUDIT FAILED:", file=sys.stderr)
    for e in errors:
        print("  -", e, file=sys.stderr)
    sys.exit(1)

print(f"AXIOM AUDIT PASSED: {checked} theorems verified (standard axioms only, zero sorry).")
PY
