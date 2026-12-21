# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `3750c51`)
- Add SECURITY.md (2026-12-02, `e5bb8cb`)
- Add docs directory (2026-12-02, `5345673`)
- Add CHANGELOG.md (2026-12-02, `d590804`)
- Add comprehensive tests to SigmaOS-live-media component (2026-11-30, `7596f03`)
- Implement live wallpaper / animated background manager (2026-11-24, `7c90d9b`)
- Add Wiki documentation link to README (2026-11-24, `51b3663`)
- Add AGENTS.md and COMPONENT.tomL for SigmaOS standards (2026-11-23, `916830d`)
- Add COMPONENT.toml manifest and sigmaos interconnect helper (2026-11-22, `fd89805`)

### Fixed

- enforce forbid(unsafe_code) with SPDX and add AAA CLI tests (2026-12-19, `e5f02c8`)
- Fix state paths per XDG/FHS: .local/state for mutable state, expand ~ paths (2026-12-07, `2268aa8`)
- implement Default trait for LiveMediaConfig and apply rustfmt (2026-11-26, `44b6981`)

### Changed

- cover live-media config — validation, path resolution, TOML roundtrip (2026-11-26, `10b9333`)
- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `521a40c`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `1fe11e4`)
- Initial SigmaOS component scaffold: live-media (2026-11-22, `6c83f94`)
