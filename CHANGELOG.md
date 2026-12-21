# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `9387544`)
- Add SECURITY.md (2026-12-02, `4238f88`)
- Add docs directory (2026-12-02, `62f95f9`)
- Add CHANGELOG.md (2026-12-02, `83e56ea`)
- enhance langchain with real implementation (2026-11-30, `21d4c01`)
- Add See Also links and fix tools-sigmaos.sh permissions (2026-11-29, `6f2a22e`)
- Add missing component files (AGENTS.md, tools-sigmaos.sh, README) (2026-11-29, `3331706`)
- Implement real CLI replacing thin scaffold entry point (2026-11-29, `d2f0cf3`)
- implement SigmaOS langchain integration component (2026-11-27, `529b54d`)
- Add README and LICENSE (2026-11-16, `fcdbf68`)
- Add langchain component domain model (2026-11-16, `2aa9b37`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `ea68b53`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `4b9f16f`)

### Changed

- Write state atomically with owner-only permissions (2026-12-02, `7956360`)
- Document CLI usage in README (2026-11-29, `c4a72e9`)
- Remove build artifacts and ignore target dir (2026-11-16, `febbd6f`)
