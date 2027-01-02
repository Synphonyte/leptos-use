# Changelog

All notable changes to this crate are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this crate adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.20.2](https://github.com/Synphonyte/leptos-use/compare/leptos-use-color-mode-v0.20.1...leptos-use-color-mode-v0.20.2) - 2027-01-02

### Fixed

- *(use_color_mode)* respect `initial_value_from_url_param_to_storage` with local storage
- *(use_color_mode)* write the mode from the URL to the cookie
- *(use_color_mode)* keep the mode from the URL when there is a cookie

### Other

- Read color mode URL parameters during Axum and Actix SSR

## [0.20.1](https://github.com/Synphonyte/leptos-use/compare/leptos-use-color-mode-v0.20.0...leptos-use-color-mode-v0.20.1) - 2026-10-20

### Added

- Re-export the shared types used in the crate's public API, so they don't need another crate to be named.

## [0.20.0] - 2026-10-20

### Added

- Initial release. This crate used to be part of [`leptos-use`](https://crates.io/crates/leptos-use) (feature `use_color_mode`).
