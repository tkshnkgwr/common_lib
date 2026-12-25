# Changelog (CHANGELOG.md) - common_lib

**English** | [日本語版](../ja/CHANGELOG.md)

All notable changes to this project will be documented in this file.

## [0.7.0] - 2026-12-25

### Added
- **egui Monochrome Vector Line Icons (`desktop::ui_icons`, `egui` feature)**:
  - Added 85 monochrome outline vector icons (`UiIcon`) rendered purely with `egui::Painter` primitives without external image or SVG dependencies.
  - Provided icon painting and widget helpers (`paint_ui_icon`, `ui_icon`, `ui_icon_heading`, `ui_icon_button`, `ui_icon_button_colored`, `ui_icon_selectable`).
  - Added bilingual 85-icon catalog (`docs/{ja,en}/UI_ICONS.md`) with a vector gallery preview (`docs/assets/ui_icons_gallery.svg`).

---

## [0.6.0] - 2026-12-16

### Added
- **Japanese Holiday Calculation Engine (`calendar::jp_holidays`, `calendar` feature)**: Built-in and external JSON holiday calculation and validation.
- **egui Titlebar Update UI (`auto_update::egui_ui`, `auto_update` + `egui` features)**: Reusable update badge and confirmation dialog controller.
- **Retryable Single Instance Guard (`desktop::acquire_single_instance_with_retry`)**: Bounded retry polling for post-update restarts.

### Fixed
- Added boundary guards in `calendar::jp_holidays` (`day_of_week`, `get_nth_monday`) and path-component validation/sanitization in `auto_update` (`swap.rs`, `check.rs`).
- Made `text::suggest_tags` sorting deterministic on score ties by breaking ties on tag name.
- Simplified `.github/workflows/release.yml` to use root repository checkout consistent with `ci.yml`.

---

## [0.5.1] - 2026-12-16

### Changed
- Updated `.github/workflows/release.yml` to publish GitHub Releases automatically (`draft: false`) with release title and changelog link.

---

## [0.5.0] - 2026-12-16

### Added
- **Self-Update & In-Place Swap Module (`auto_update`, `auto_update` feature)**:
  - GitHub Releases API querying with ETag/TTL caching, retries, prerelease channel, and skipped-version support.
  - Cancellable streaming downloads with progress callbacks, mandatory-by-default SHA-256 verification, and ZIP extraction.
  - Windows file-lock-safe `.old` in-place rename & swap, pair-binary synchronization, and process restart utilities.
  - Startup cleanup for `*.old` binaries and temporary staging remnants, size-rotated logging, and `MockReleaseBuilder` test fixtures.
  - Added opt-in dependencies (`ureq`, `zip`, `sha2`, `semver`, `serde_json`, `thiserror`) under the `auto_update` and `full` features.
- **New Shared Utility Modules**:
  - `fs::recent` (MRU & favorite file manager `RecentManager`), `fs::archive` (safe ZIP browsing & extraction with CP932 & ZIP-bomb guard, `archive` feature).
  - `diagnostics::panic_log` (shared crash/panic log hook, fatal error recorder, and log rotation).
  - `text::ja_conv` (full/half-width, kana, case conversion), `text::migemo` (Romaji-to-Japanese incremental search with built-in and SKK dictionary support, `migemo` feature).
  - `desktop::ime` (Windows IME ON/OFF control), `desktop::window_state` (JSON window bounds persistence & multi-monitor safety guard, `window_state` feature), `desktop::shell_integration` (Windows Explorer context menu & SendTo integration, `windows_shell` feature).
  - Added `Error::Serialization(String)` variant.
- **Benchmarks & Quality Infrastructure**:
  - Added `criterion` benchmarks (`benches/text_diff.rs`, `benches/encoding.rs`).
  - Added `.gitattributes` to enforce LF line endings and updated `.github/workflows/ci.yml` and `release.yml` to verify `--all-features` and `cargo doc`.

### Changed
- Upgraded optional `egui` dependency from `0.29` to `0.38` (`Arc<FontData>` support in `FontDefinitions`).
- Optimized `compute_diff` backtracking from `Vec::insert(0)` to `push` + `reverse`, and upgraded `format_bytes` precision to `f64`.

### Fixed
- Fixed an index-out-of-bounds panic in `crypto::encrypt_data` / `decrypt_data` when given an empty key phrase.
- Fixed wrong civil-from-days constants in `auto_update::log::format_utc_timestamp` that caused boundary-date underflows.
- Added path-traversal validation for download asset and staging names, 64-hex validation in `parse_checksum`, safer rollback cleanup in `swap.rs`, and `UpdateStatus::Failed` transition on `UpdateManager::apply` errors.
- Fixed case-sensitivity bug in `text::count_occurrences` and missing regex escaping for non-romaji characters in `text::migemo`.
- Aligned non-Windows `desktop::ime::set_ime_open_status` stub return value with RustDoc (`false`) and wrapped panic hook callbacks in `catch_unwind`.

### Removed
- Removed the legacy root `CHANGELOG.md` in favor of `docs/en/CHANGELOG.md` and `docs/ja/CHANGELOG.md`.

---

## [0.4.0] - 2026-10-27

### Changed
- **License Migration**:
  - Migrated project license from MIT License to GNU General Public License v3.0 or later (GPL-3.0-or-later).
  - Updated license declarations and badges across `Cargo.toml`, `LICENSE`, `README.md`, and `README_JA.md`.

---

## [0.3.0] - 2026-10-09

### Added
- **Encoding & Line Ending Detection & Decoding Module (`encoding`)**:
  - `detect_encoding`: Automatic detection for UTF-8, UTF-8 BOM, Shift_JIS, and EUC-JP.
  - `detect_line_ending`: Automatic detection for CRLF, LF, CR, Mixed, and None line endings.
  - `to_utf8_lossy`: Safe, lossy UTF-8 conversion handling malformed bytes and Japanese encodings.
- **Filesystem & Path Module (`fs`)**:
  - `fs::path::expand_env_vars`: Safe expansion of `%USERPROFILE%`, `$HOME`, and `~`.
  - `fs::path::normalize_path`: Disk-access-free logical path normalization (`.`, `..`).
  - `fs::icon::get_file_icon`, `get_dir_icon`, `get_icon`: Lightweight emoji icon mapping by filename, extension, and directory.
- **Data Encryption & Decryption Module (`crypto`)**:
  - `encrypt_data`, `decrypt_data`, `is_encrypted`: Lightweight XOR + Base64 encryption and decryption.
- **Desktop Extension Module (`desktop`)**:
  - `desktop::font::setup_japanese_fonts`: Automatic system Japanese font setup for `egui` (`egui` feature).
  - `desktop::toast::show_toast`: Windows native desktop toast notifications (`toast` feature).
  - `desktop::toast::play_system_sound`: System sound playback via Win32 `MessageBeep`.
- **Feature Flag Dependency Separation**:
  - Decoupled lightweight CLI defaults (`default`) from GUI/notification features (`egui`, `toast`, `full`).
- **Extended Error Types (`error`)**:
  - Added `Error::Toast`, `Error::Io`, and `From<std::io::Error>` implementation.

---

## [0.2.0] - 2026-07-22

### Added
- Restructured documentation for full multilingual support (`docs/ja/`, `docs/en/`).
- Added testing guide (`docs/en/TESTING.md`, `docs/ja/TESTING.md`) and release manual (`docs/en/RELEASE.md`, `docs/ja/RELEASE.md`).
- Updated AI Agent guidelines (`AGENTS.md`).

---

## [0.1.0] - 2026-03-31

### Added
- Initial release of `common_lib`.
- Windows single instance execution guard (`check_single_instance` and `desktop::acquire_single_instance`).
- Line-by-line text diff calculation engine using LCS (`compute_diff`).
- Word occurrence counting (`count_occurrences`), human-readable byte formatting (`format_bytes`), and tag suggestion algorithm (`suggest_tags`).
- Initial setup for documentation and CI/CD pipelines.
