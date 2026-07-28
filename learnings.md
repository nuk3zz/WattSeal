# Learnings

## 2026-07-28 — Sri Lankan adaptation

- The repository was forked through GitHub, retaining the upstream relationship
  to `Daminoup88/WattSeal` and its GPL-3.0 license.
- The domestic tariff must be calculated from the household total, billing
  length, and PC energy difference. A single marginal rate is inaccurate at
  category and block boundaries.
- Schema v3 can add billing periods and replace legacy UI settings without
  touching timestamped sensor rows. Completed costs retain their tariff
  version.
- Noto Sans Sinhala regular and bold must be embedded and selected as the
  default family for reliable Sinhala shaping across portable Windows systems.
- The responsive Iced grid is based on logical window pixels, which preserves
  Windows DPI/accessibility scaling.
- Local test builds require `RUSTFLAGS='-C panic=unwind'` because the repository
  applies `panic=abort` to non-Windows targets; normal checks and release builds
  use the repository configuration.
- Workspace tests, compile checks, release build, and live normal/fullscreen
  visual checks passed. Existing macOS-only GPU conditional warnings remain
  unrelated to this adaptation.
- A newly created GitHub fork may report Actions as enabled while no workflows
  are registered. Reapplying the repository Actions permission registers the
  inherited workflows before the next pull-request synchronization event.
- Release CI intentionally targets Windows x64 first and macOS Apple Silicon
  second. Linux source support remains inherited from upstream, but the Sri
  Lankan edition does not spend CI time on or publish a Linux artifact.
- Public release documentation should simply present Windows and macOS support
  without calling attention to platforms outside the selected release scope.
- A raw Mach-O executable is not a macOS disk image and cannot become one by
  renaming it. macOS releases must package the binary as `WattSeal.app` with an
  Info.plist and icon, ad-hoc sign the bundle, and place it in a real DMG.
