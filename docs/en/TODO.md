# Roadmap & Todo (TODO.md) - common_lib

**English** | [日本語版](../ja/TODO.md)

Tracking implementation status, immediate tasks, and future backlog items for `common_lib`.

---

## 1. Implemented Features (Done)

### Core Features (default)
- **Encoding & Line Ending Detection & Decoding (`encoding`)**:
  - Automatic detection of UTF-8, UTF-8 BOM, Shift_JIS, and EUC-JP (`detect_encoding`).
  - Automatic detection of CRLF, LF, CR, Mixed, and None line endings (`detect_line_ending`).
  - Safe, lossy conversion to UTF-8 handling malformed bytes and Japanese encodings (`to_utf8_lossy`).
- **Filesystem, Paths, MRU & Safe Archives (`fs`)**:
  - Safe environment variable expansion for `%USERPROFILE%`, `$HOME`, and `~` (`fs::path::expand_env_vars`).
  - Pure logical path normalization resolving `.` and `..` without disk access (`fs::path::normalize_path`).
  - Lightweight file extension, filename, and directory emoji icon mapping (`fs::icon::get_file_icon`, `get_dir_icon`, `get_icon`).
  - Most Recently Used (MRU) & favorite history manager (`fs::recent::RecentManager`).
  - Safe ZIP browsing & extraction with CP932 and Zip-Slip / Zip-Bomb protection (`fs::archive`, `archive` feature).
- **Diagnostics & Crash Logging (`diagnostics`)**:
  - Shared panic hook, fatal error recorder, and log rotation for GUI/TUI/CLI apps (`diagnostics::panic_log`).
- **Data Encryption & Decryption (`crypto`)**:
  - Lightweight XOR + Base64 encryption without external dependencies (`encrypt_data`, `decrypt_data`, `is_encrypted`).
- **Single Instance Guards (`desktop`)**:
  - Windows API (`CreateMutexW`) single instance check (`check_single_instance`).
  - `SingleInstanceGuard` and `acquire_single_instance` RAII guard holding locks during app lifetime.
  - Fallback dummy structs and stubs for non-Windows platforms.
- **Text Diff, Japanese Conversion & Migemo (`text`)**:
  - Line-by-line diff calculation using LCS dynamic programming (`compute_diff`).
  - Case-insensitive occurrence counting (`count_occurrences`).
  - Human-readable byte formatting (`format_bytes`).
  - Weighted tag suggestion algorithm (`suggest_tags`).
  - Full/half-width, kana, and case conversion (`text::ja_conv::convert_text`, `ConversionType`).
  - Romaji-to-Japanese incremental search regex builder with built-in and SKK dictionaries (`text::migemo::MigemoEngine`, `migemo` feature).

### GUI, Desktop & Self-Update Features (Opt-in & Windows)
- **Windows IME Control (`desktop::ime`)**:
  - Query and toggle IME ON/OFF state for the current process foreground window (`get_ime_open_status`, `set_ime_open_status`).
- **Window Bounds Persistence & Safety Guard (`desktop::window_state`, `window_state` feature)**:
  - JSON persistence of window position/size with multi-monitor off-screen recovery guard (`WindowState`, `WindowConstraints`).
- **Windows Shell Integration (`desktop::shell_integration`, `windows_shell` feature)**:
  - Windows Explorer context menu and SendTo shortcut registration/removal (`ShellAppConfig`).
- **egui Automatic Japanese Font Setup (`desktop::font`, `egui` feature)**:
  - Automatically scans and registers system Japanese fonts on Windows (Meiryo, Yu Gothic, MS Gothic), macOS, and Linux into `egui 0.38` (`Arc<FontData>`) with fallbacks to prevent tofu (□) characters.
- **egui Monochrome Vector Line Icons (`desktop::ui_icons`, `egui` feature)**:
  - Provides 85 monochrome outline vector icons (`UiIcon`) drawn purely with `egui::Painter` primitives (zero external image/SVG dependencies), plus icon headings, buttons, and selectable toggles (`ui_icon`, `ui_icon_heading`, `ui_icon_button`, `ui_icon_button_colored`, `ui_icon_selectable`).
- **Windows Toast Notifications & Sounds (`desktop::toast`, `toast` feature)**:
  - Native Windows desktop toast notifications via `notify-rust` (`show_toast`).
  - Native system sound playback (Information, Warning, Error, OK) via Win32 `MessageBeep` (`play_system_sound`).
- **Self-Update & In-Place Swap Engine (`auto_update`, `auto_update` feature)**:
  - Integrated GitHub Releases version checking (with TTL cache, ETag, retries, prerelease/skip-version controls), cancellable streaming download with progress callbacks, mandatory SHA-256 verification and ZIP extraction, Windows file-lock-safe `.old` rename & swap with pair-binary sync, startup cleanup, size-rotated logging, `egui_ui` titlebar badge/dialog controller (`auto_update` + `egui`), and a local mock test harness (`MockReleaseBuilder`).
- **Japanese Holiday Calculation Engine (`calendar::jp_holidays`, `calendar` feature)**:
  - Type-safe calculation of fixed holidays, Happy Mondays, Imperial birthdays, equinoxes, substitute/national holidays, and yearly overrides from built-in or external JSON rules.

### Quality & Infrastructure
- **Feature Flag Dependency Separation**:
  - Complete decoupling between lightweight CLI defaults (`default`) and opt-in features (`windows_desktop`, `egui`, `toast`, `window_state`, `windows_shell`, `archive`, `migemo`, `calendar`, `auto_update`, `full`).
- **Automated Testing & Benchmarks**:
  - 80 unit tests and 27 doc-tests fully passing (107 tests in total).
  - Criterion benchmarks for LCS diff computation (`benches/text_diff.rs`) and encoding detection (`benches/encoding.rs`).
- **CI/CD Pipeline**:
  - GitHub Actions for build, test, Clippy, and Rustfmt checks.
- **Multilingual Documentation**:
  - Full dual-language documentation structure (`docs/ja/` and `docs/en/`).

---

## 2. Immediate Tasks (Todo)

### [Todo]
- **Non-Windows CI Test Expansion**:
  - Run GitHub Actions on Linux and macOS runners to ensure cross-platform compatibility continuously.

---

## 3. Backlog & Future Enhancements

- **Cross-platform Single Instance Guards**:
  - Implement file lock (`flock`) or UNIX domain socket fallbacks for Linux / macOS platforms.
- **Streaming / Chunked Encoding Detection**:
  - Support buffer reading from `std::io::Read` without loading huge files entirely into memory.
- **Interactive Toast Notification Callbacks (`desktop::toast`)**:
  - Support button actions and click callbacks on toast notifications.
- **Code Coverage Visualization**:
  - Integrate Codecov in CI to display test coverage badges.
- **Advanced Tag Suggestion Algorithm**:
  - Introduce TF-IDF scoring and language-aware tokenization for `suggest_tags`.
