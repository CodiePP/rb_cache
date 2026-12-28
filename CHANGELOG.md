# Changelog

This file lists the notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- **Breaking:** `get` now takes `&mut self`, because a read marks the entry as recently used.

### Fixed

- Eviction is now LRU (least recently used), as documented. Before, the oldest inserted entry was
  evicted. `insert`, `get` and `get_mut` count as use, not: `contains_key` and `iter`.
- The CI cache key now changes when `Cargo.toml` or `Cargo.lock` changes.

## [1.0.0] - 2026-01-19

### Added

- `RingBufferCache`, a fixed-size cache with `insert`, `get`, `get_mut`, `contains_key`, `len`,
  `is_empty`, `capacity`, `clear` and `iter`. It evicts the oldest inserted entry when full.
