# 0.1.0-rc.3 preview evidence ([#123](https://github.com/cadence-typing/cadence/issues/123))

The immutable tag `v0.1.0-rc.3` names `a7ba980c0f79ffbe0464bbce8664624eb49ec2b1`.
This directory records the **candidate and builds**, not stable promotion or
a claim that an installation succeeded from the public release. The source of
publication status is the [tag workflow](https://github.com/cadence-typing/cadence/actions/runs/50270161169)
and the release tracker. The later work on coaching is not in this candidate.

## Qualification · 2026-12-18

- `candidate.json` and `qualify.txt`: `./ci qualify` froze
  `cand-32f4c4e14c1999b207892cd2220135d4`, profile `linux-x86_64-v1`.
  The twelve automated gates passed on attempt one. Local verification of
  previously recorded evidence does not replace tagged extraction, Lean,
  axiom audit and mutant calibration. Admission was **refused**: the owner
  WSL terminal check (#98) is pending and Buildbot recovery (#14) is
  unsupported. This is an unsigned, unpromoted preview (#13).
- `performance.json`: 12,000 keys; reducer, 120×40 frame and input-to-frame
  p99 were 66, 96 and 178 µs on the recorded host. `performance-calibration.json`
  is the deliberately slow negative run, not another passing sample.
- `upgrade-rc2-to-rc3.txt`: two synthetic sessions saved by the published
  rc.2 binary survived the upgrade with the same schema (7), sequences,
  digests and evidence. After rc.3 saved a third, rc.2 could read all three.
  The `numpad-full` fixture uses `standard`, not a real layout observation.
- `live-pty.txt`: a separate round trip drove the real Linux terminal path
  in a temporary HOME with US layout and `--minutes 5 --track numpad
  --utc-offset +00:00`. Each binary typed `1+`, Backspace, `*`, then ended
  the session and exited review. Session exports agreed before and after the
  rc.3 write; both sessions were live `operators` records. The first harness
  attempt closed the PTY before waiting for process exit and failed its exit
  assertion. The recorded run kept the master open until the process exited.
  This does not discharge the owner journey.

## Independent builds

Both workflow artifacts passed `sha256sum -c SHA256SUMS`. A direct `cmp`
of the executable, tarball and checksum list between `dist-a` and `dist-b`
found all three byte-identical. `SHA256SUMS` also matched the local build.
The gate image identities differed; they are build metadata, not bundled
assets. No claim that the images themselves are reproducible.

- A: `sha256:a9b5a592ee334a14a6204634ec319e03b81434e8dfacffde2ab7f83bcdb5287f`
- B: `sha256:e37685650af0ff95aed56c610ace5f3b3512d9fab5f20138fa7b829f04132d85`
