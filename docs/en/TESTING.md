# Testing Guide (TESTING.md) - common_lib

**English** | [日本語版](../ja/TESTING.md)

Guidelines, testing principles, and execution procedures for unit testing and quality verification in `common_lib`.

---

## 1. Testing Overview

`common_lib` is a core utility crate consumed by desktop applications. Comprehensive unit tests and automated verification are conducted to maintain high reliability and stability.

Key Testing Aspects:

- **Encoding & Line Endings (`encoding`)**: Automatic detection of UTF-8/BOM/Shift_JIS/EUC-JP, line ending styles (CRLF, LF, CR, Mixed, None), and safe lossy decoding of malformed byte sequences.
- **Paths, Icons, MRU & Safe Archives (`fs`)**: `%USERPROFILE%`/`$HOME`/`~` expansion, logical path normalization, emoji icon mapping, `RecentManager` history/favorites/persistence, and `fs::archive` CP932 decoding, path-traversal sanitization, and ZIP roundtrip (`archive` feature).
- **Diagnostics & Panic Logging (`diagnostics`)**: UTC timestamp formatting, structured crash report generation, fatal error recording, and log rotation.
- **Single Instance, IME & Desktop Extensions (`desktop`)**: Named Mutex & RAII guard, IME non-panic checks, `WindowState` JSON persistence & multi-monitor safety guard (`window_state` feature), `ShellAppConfig` builder (`windows_shell` feature), egui Japanese font registration (`egui` feature), and toast/sound playback (`toast` feature).
- **Data Obfuscation (`crypto`)**: Roundtrip encryption/decryption, empty-input/empty-key safety, and wrong-key rejection.
- **Text Diff, Japanese Conversion & Migemo (`text`)**: LCS diffing, case-insensitive counting, byte formatting, tag suggestion, `ja_conv` conversions, and `MigemoEngine` romaji/sokuon/SKK/metacharacter escaping (`migemo` feature).
- **Auto-Update Engine (`auto_update`, `auto_update` feature)**: Path-traversal validation, 64-hex SHA-256 checksum parsing, UTC timestamp boundary checks, `egui_ui` progress/error formatting (`auto_update` + `egui`), and `MockReleaseBuilder` test harness.
- **Japanese Holidays (`calendar`, `calendar` feature)**: Fixed holidays, Happy Monday transitions, Imperial birthdays, equinoxes, substitute/national holidays, 1948 boundary, 2020/2021 overrides, and JSON config validation errors.

---

## 2. Running Tests

### Unit Tests Execution (Default Features)

```bash
cargo test
```

### Run Tests with All Features Enabled

```bash
cargo test --all-features
```

### Run Specific Test Case or Module

```bash
cargo test encoding::tests
cargo test test_normalize_path
```

### Running Benchmarks (`criterion`)

Performance benchmarks are available for LCS diff computation (`benches/text_diff.rs`) and encoding detection (`benches/encoding.rs`). HTML reports are generated under `target/criterion/report/index.html`.

```bash
# Run all benchmarks
cargo bench --bench text_diff --bench encoding

# Run individual benchmark suites
cargo bench --bench text_diff
cargo bench --bench encoding
```

### Pre-commit Quality Pipeline

All the following commands must pass with zero errors and warnings before completing changes:

```bash
# 1. Run all tests and doc-tests
cargo test --all-features

# 2. Linter (Clippy)
cargo clippy --all-features -- -D warnings

# 3. Formatting Verification
cargo fmt --check

# 4. Rustdoc Build Verification
cargo doc --all-features --no-deps
```

---

## 3. Test Writing Guidelines

1. **In-module Tests**:
   - Place `#[cfg(test)] mod tests` at the bottom of each source file (`text.rs`, `desktop.rs`, `lib.rs`) to test private functions and internal logic.
2. **Panic Avoidance**:
   - Verify that invalid or edge case inputs return appropriate `Err` variants or safe fallback values without panicking.
3. **Target Conditional Compilation**:
   - Use `#[cfg(target_os = "windows")]` or `#[cfg(not(target_os = "windows"))]` for OS-dependent test scenarios.
