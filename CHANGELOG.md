# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No items.

## [0.3.0] - 2026-12-26

### Added

- Feature flag `from_md`.
- Feature flag `from_rs`.
- `{ver}` variable in copy guard.

### Changed

- Update dependencies.
- Polish documentation.
- Prevent warning `rustdoc::redundant_explicit_links`.
- Change approach of copy guard.

### Removed

- Special link keyword `doc_share::Self`.

## [0.2.0] - 2026-04-18

### Added

- `doc_on_only` is released.

### Fixed

- `Self` in API link is not considered. (#1)
- Copy guard with reference link. (#2)

### Changed

- Polish documentation.

## [0.1.0] - 2026-03-20

### Added

- Initial release.

[unreleased]: https://github.com/nossie531/rich_range/releases/tag/v0.3.0...HEAD
[0.3.0]: https://github.com/nossie531/rustdoc_copy/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/nossie531/rustdoc_copy/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/nossie531/rustdoc_copy/releases/tag/v0.1.0
