# Functional Specification (SPEC.md) - common_lib

**English** | [日本語版](../ja/SPEC.md)

`common_lib` is a shared foundational library written in Rust for an ecosystem of 16 personal tools and applications. It provides core cross-platform utilities (character encoding/newline detection, text diffing, environment variable expansion, path normalization, encryption, and file icon resolution) along with opt-in extensions (egui Japanese font setup, Windows toast notifications/sounds, single-instance locks, and GitHub Releases self-update with in-place binary swapping).

---

## 1. Supported Platforms & Dependencies

### Target OS
- **Windows** (Single-instance guards, toast notifications, system sounds, and font discovery)
- **Linux / macOS** (Core utilities run cross-platform; GUI font discovery supports respective OS standard paths)

### Rust Edition
- Rust 2024

### Dependencies
- `encoding_rs = "0.8"` (Core dependency for encoding detection & decoding)
- `serde = { version = "1.0", features = ["derive"] }` (Serialization for diff models and enums)
- `egui = { version = "0.38", optional = true }` (Opt-in GUI Japanese font setup)
- `notify-rust = { version = "4", optional = true }` (Opt-in Windows toast notifications)
- `regex = { version = "1.11", optional = true }` (Opt-in regex builder for `migemo`)
- `ureq = { version = "3.6", features = ["json", "platform-verifier", "win-system-proxy"], optional = true }` (Opt-in HTTP/TLS client for `auto_update`)
- `zip = { version = "9.9", default-features = false, features = ["deflate"], optional = true }` (Opt-in ZIP extraction for `archive` & `auto_update`)
- `sha2 = { version = "0.11", optional = true }` (Opt-in SHA-256 verification for `auto_update`)
- `semver = { version = "1.0", optional = true }` (Opt-in SemVer comparison for `auto_update`)
- `serde_json = { version = "1.0", optional = true }` (Opt-in JSON persistence & parsing for `window_state`, `calendar`, and `auto_update`)
- `thiserror = { version = "2", optional = true }` (Opt-in error derivation for `auto_update`)
- `[target.'cfg(target_os = "windows")'.dependencies]`
  - `windows = { version = "0.62.2", features = ["Win32_System_Threading", "Win32_Foundation", "Win32_Security", "Win32_UI_WindowsAndMessaging", "Win32_System_Diagnostics_Debug"] }`
  - `winreg = { version = "0.56", optional = true }` (Opt-in Windows registry integration for `windows_shell`)

### Feature Flags

| Feature           | Default | Dependency                                                 | Role & Capabilities                                                                               |
| :---------------- | :------ | :--------------------------------------------------------- | :------------------------------------------------------------------------------------------------ |
| `default`         | Enabled | None (Core)                                                | `encoding`, `fs` (+`recent`), `diagnostics`, `crypto`, `text` (+`ja_conv`), `desktop` (+`ime`)    |
| `windows_desktop` | Off     | None (Win32)                                               | RAII single instance guard (`acquire_single_instance`, `acquire_single_instance_with_retry`)      |
| `egui`            | Off     | `egui`                                                     | egui Japanese font setup (`setup_japanese_fonts`) & monochrome line icons (`ui_icons`)            |
| `toast`           | Off     | `notify-rust`                                              | Windows desktop toast notifications (`show_toast`)                                                |
| `window_state`    | Off     | `serde_json`                                               | Window bounds JSON persistence & multi-monitor safety guard (`WindowState`)                       |
| `windows_shell`   | Off     | `winreg`                                                   | Windows Explorer context menu & SendTo registration (`ShellAppConfig`)                            |
| `archive`         | Off     | `zip`                                                      | Safe ZIP archive browsing & extraction with CP932 & ZIP-bomb guard (`fs::archive`)                |
| `migemo`          | Off     | `regex`                                                    | Romaji-to-Japanese incremental search regex builder (`MigemoEngine`)                              |
| `calendar`        | Off     | `serde_json`                                               | Japanese national holiday calculation & JSON config validation (`calendar::jp_holidays`)          |
| `auto_update`     | Off     | `ureq`, `zip`, `sha2`, `semver`, `serde_json`, `thiserror` | GitHub Releases check, SHA-256 verify, in-place swap (`auto_update`; +`egui` enables `egui_ui`)   |
| `full`            | Off     | All                                                        | Enables all optional features above at once                                                       |

---

## 2. API Specifications

### 2.1 Encoding & Line Ending Module (`encoding`)

#### `fn detect_encoding(bytes: &[u8]) -> EncodingType`
- **Description**: Automatically detects character encoding from raw bytes.
- **Evaluation Order**:
  1. UTF-8 BOM (`0xEF, 0xBB, 0xBF`)
  2. Binary control characters detection (`EncodingType::Unknown`)
  3. ASCII range (`<= 0x7F`) ➔ `EncodingType::Utf8`
  4. UTF-8 multibyte validation ➔ `EncodingType::Utf8`
  5. JIS score evaluation and `encoding_rs` validation for Shift_JIS / EUC-JP
- **Returns**: [`EncodingType`] (`Utf8`, `Utf8Bom`, `ShiftJis`, `EucJp`, `Unknown`)

#### `fn detect_line_ending(bytes: &[u8]) -> LineEnding`
- **Description**: Detects newline style within byte slices.
- **Returns**: [`LineEnding`] (`Lf`, `Crlf`, `Cr`, `Mixed`, `None`)

#### `fn to_utf8_lossy(bytes: &[u8]) -> String`
- **Description**: Automatically detects encoding and safely decodes to a UTF-8 `String`. Strips UTF-8 BOM, decodes Shift_JIS and EUC-JP, and replaces unmapped bytes with `U+FFFD` without panicking.

---

### 2.2 Filesystem & Path Module (`fs`)

#### 2.2.1 Path Operations (`fs::path`)

##### `fn expand_env_vars(path_str: &str) -> PathBuf`
- **Description**: Safely expands environment variables and tilde notation.
- **Supported Syntax**:
  - Windows style: `%USERPROFILE%`, `%APPDATA%`, `%TEMP%`, etc.
  - Unix expanded style: `${HOME}`, `${USER}`, etc.
  - Unix style: `$HOME`, `$USER`, etc.
  - Tilde: `~`, `~/path`, `~\path` (resolves `USERPROFILE` on Windows, `HOME` on Unix)
- **Behavior**: Unrecognized variables are preserved. Leading and trailing quotes/spaces are trimmed.

##### `fn normalize_path(path: &Path) -> PathBuf`
- **Description**: Cleans up path components logically without filesystem access.
- **Behavior**: Drops `.` (current dir) and resolves `..` (parent dir). Safe and fast for non-existent paths.

#### 2.2.2 Icon Resolution (`fs::icon`)

##### `fn get_file_icon(path: &Path) -> &'static str`
- **Description**: Returns an emoji icon based on filename or extension.
- **Examples**: `.rs` ➔ 🦀, `.md` ➔ 📝, `.xlsx` ➔ 📊, `.pdf` ➔ 📕, `Cargo.toml` ➔ 📦, `Cargo.lock` ➔ 🔒, `.env` ➔ 🔑, `.gitignore` ➔ 🙈, `Dockerfile` ➔ 🐳, `Makefile` ➔ 🛠. Fallback is 📄.

##### `fn get_dir_icon(path: &Path) -> &'static str`
- **Description**: Returns an emoji icon based on directory name.
- **Examples**: `src` ➔ 📂, `tests` ➔ 🧪, `target` ➔ 🔨, `node_modules` ➔ 📦, `.git` ➔ 🐙, `docs` ➔ 📚, `.vscode` ➔ 💡, `assets` ➔ 🖼. Fallback is 📁.

##### `fn get_icon(path: &Path, is_directory: bool) -> &'static str`
- **Description**: Delegates to `get_dir_icon` or `get_file_icon` based on `is_directory`.

---

### 2.3 Desktop Module (`desktop`)

#### 2.3.1 Single Instance Lock

##### `fn check_single_instance(mutex_name: &str, app_name: &str) -> crate::Result<()>`
- **Description**: Verifies single instance execution via Named Mutex. Active on Windows; no-op on other platforms.

##### `fn acquire_single_instance(mutex_name: &str) -> Option<SingleInstanceGuard>`
- **Description**: Returns a guard holding the Named Mutex (`windows_desktop` feature). Automatically drops and closes handle upon exiting scope.

#### 2.3.2 egui Japanese Font Setup (`desktop::font`, `egui` feature)

##### `fn setup_japanese_fonts(ctx: &egui::Context) -> bool`
- **Description**: Automatically discovers and registers installed Japanese fonts on Windows, macOS, and Linux to prevent tofu (□) characters in `egui`. Registers fonts to Proportional and Monospace families, and sets up Serif when available.
- **Returns**: `true` if fonts were loaded and applied, `false` otherwise.

#### 2.3.3 egui Monochrome Vector Line Icons (`desktop::ui_icons`, `egui` feature)

Renders 85 OS- and font-independent, high-DPI-crisp monochrome outline icons using only `egui::Painter` primitives without any external image or SVG dependencies. See [UI_ICONS.md](./UI_ICONS.md) for the complete 85-icon catalog and visual motifs.

##### `enum UiIcon` (`#[non_exhaustive]`)
- **Categories (85 variants in total)**:
  - Files, Trees & Search (`Folder`, `FolderOpen`, `FileText`, `FilePlus`, `Search`, `ZoomIn`, `ZoomOut`, `Outline`, `Filter`, `Sort`)
  - Layout & Window (`Sidebar { active }`, `Minimap { active }`, `Maximize`, `Minimize`, `Pin`, `CollapseAll`)
  - Navigation & Arrows (`ArrowUp/Down/Left/Right`, `ChevronUp/Down/Left/Right`, `SwapHorizontal`, `Home`, `Menu`, `MoreHorizontal`, `MoreVertical`, `ExternalLink`)
  - Edit, Actions & Transfer (`Pencil`, `Copy`, `Scissors`, `Clipboard`, `SelectAll`, `Save`, `Trash`, `Plus`, `Minus`, `Close`, `Undo`, `Redo`, `Download`, `Upload`, `Refresh`, `Sync`, `Printer`)
  - Status, Notifications & Help (`Check`, `CheckCircle`, `XCircle`, `Info`, `HelpCircle`, `AlertTriangle`, `Bell`, `Lightbulb`, `Sparkles`)
  - Settings, Display & Theme (`Gear`, `Sliders`, `Wrench`, `Keyboard`, `Eye`, `EyeOff`, `Sun`, `Moon`, `Lock`, `Unlock`, `Zap`)
  - Media & Timers (`Play`, `Pause`, `Stop`, `SkipForward`, `VolumeOn`, `VolumeMuted`, `Stopwatch`, `Clock`)
  - Development & Utilities (`GitBranch`, `Diagram`, `Package`, `Cloud`, `Link`, `Terminal`, `Calendar`, `Star`, `Bookmark`, `Tag`)

##### Provided Functions
- `fn paint_ui_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32)`: Paints a monochrome line icon inside `rect` (stroke width auto-scales within `1.1px–1.8px`).
- `fn ui_icon(ui: &mut egui::Ui, icon: UiIcon, size: f32, color: Color32) -> egui::Response`: Allocates and draws an icon widget at `size`.
- `fn ui_icon_heading(ui: &mut egui::Ui, icon: UiIcon, title: &str)`: Draws a heading (`ui.heading` equivalent) preceded by an icon.
- `fn ui_icon_button(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response`: Draws a standard button with an icon (icon-only compact button when `label` is empty).
- `fn ui_icon_button_colored(ui: &mut egui::Ui, icon: UiIcon, label: &str, bg_override: Option<Color32>, fg_override: Option<Color32>) -> egui::Response`: Draws an icon button with optional custom background/foreground colors.
- `fn ui_icon_selectable(ui: &mut egui::Ui, selected: bool, icon: UiIcon, label: &str) -> egui::Response`: Draws a selectable icon label for tabs, toggles, or settings categories.

#### 2.3.4 Windows Toast Notifications & Sounds (`desktop::toast`)

##### `fn show_toast(title: &str, message: &str) -> crate::Result<()>`
- **Description**: Shows Windows native toast notifications via `notify-rust` (`toast` feature).

##### `fn play_system_sound(sound_type: SoundType)`
- **Description**: Plays Windows native notification sounds via Win32 `MessageBeep`.
- **`SoundType`**: `Ok`, `Info`, `Warning`, `Error`, `Question`.

---

### 2.4 Cryptography Module (`crypto`)

#### `fn encrypt_data(plain_text: &str, key: &str) -> String`
- **Description**: Encrypts plaintext via XOR cipher and Base64 encoding.

#### `fn decrypt_data(encrypted_text: &str, key: &str) -> Result<String, String>`
- **Description**: Decodes and decrypts Base64 XOR ciphertext.

#### `fn is_encrypted(text: &str) -> bool`
- **Description**: Validates whether text is a valid Base64 encrypted string.

---

### 2.5 Text Processing Module (`text`)

#### `fn compute_diff(old_text: &str, new_text: &str) -> Vec<DiffPart>`
- **Description**: Line-by-line text comparison using LCS dynamic programming.

#### `fn count_occurrences(text: &str, word: &str) -> usize`
- **Description**: Case-insensitive word frequency counter.

#### `fn format_bytes(bytes: u64) -> String`
- **Description**: Converts raw bytes to human-readable format (`1.0K`, `2.3M`, `4.5G`, `999B`).

#### `fn suggest_tags(title: &str, content: &str, description: &str, candidate_tags: &[String], current_tags: &[String]) -> Vec<(String, usize)>`
- **Description**: Evaluates word frequency with double-weighted titles to suggest top-5 tags.

---

### 2.6 Error Handling (`error`)

```rust
#[derive(Debug)]
pub enum Error {
    MutexCreation(String),
    AlreadyRunning(String),
    Toast(String),
    Io(String),
    Serialization(String),
}
```

- Implements `std::error::Error`, `std::fmt::Display`, and `From<std::io::Error>`.

---

### 2.7 Auto-Update Module (`auto_update`, `auto_update` feature)

Provides an application-agnostic self-update and Windows in-place binary swap engine backed by GitHub Releases.

#### 2.7.1 High-Level Facade (`UpdateManager` / `UpdateStatus`)
- **`UpdateManager::new(config: UpdateConfig) -> Self`**: Initializes the manager in `UpdateStatus::Idle`.
- **`check(&self, force: bool) -> auto_update::Result<UpdateCheckResult>`**: Queries GitHub Releases and transitions status through `Checking` ➔ `UpToDate` / `UpdateAvailable` / `Failed`.
- **`download(&self, release, target_asset, sha256_asset, staging_parent) -> auto_update::Result<PathBuf>`**: Performs streaming download, SHA-256 verification, and ZIP extraction, transitioning `Downloading` ➔ `ReadyToApply`. Supports cancellation via `cancel_download()`.
- **`apply(&self, staging_dir: &Path) -> auto_update::Result<()>`**: Renames the running executable to `.old` and copies the new binary into place (with optional pair-binary synchronization).
- **`apply_and_restart(&self, staging_dir: &Path)` / `apply_and_restart_with_args(&self, staging_dir: &Path, args: &[OsString])`**: Applies the swap, spawns the updated process, and exits the current process.
- **`update_runtime_options(...)` / `status()` / `status_handle()`**: Supports runtime overrides (cache TTL, prerelease channel, skipped version) and thread-safe status polling for UI threads.

#### 2.7.2 Configuration Builder (`UpdateConfig`)
- **`UpdateConfig::new(repo_owner, repo_name, current_version, target_bin_name)`**: Creates configuration with safe defaults (`cache_ttl_secs = 86400`, `require_checksum = true`, `include_prerelease = false`, `max_retries = 2`).
- Builder methods: `with_pair_bin`, `with_asset_filter`, `with_cache_dir`, `with_cache_ttl_secs`, `with_require_checksum`, `with_api_base_url`, `with_include_prerelease`, `with_skipped_version`, `with_max_retries`, `with_log_path`.
- **`default_platform_asset_filter() -> String`**: Builds the default asset filter string from the current OS and architecture (e.g., `"windows-x86_64"`).

#### 2.7.3 Low-Level APIs & Utilities
- **Check (`check`)**: `check_for_update`, `fetch_latest_release_from_github`, `ReleaseInfo`, `AssetInfo`, `UpdateCheckResult`. Supports ETag/TTL caching and transient network retries.
- **Download & Verify (`download`)**: `download_and_extract`, `download_and_extract_cancellable`, `extract_zip`, `parse_checksum`, `fetch_checksum_content`, `ProgressCallback`.
- **Swap & Restart (`swap`)**: `swap_in_place`, `swap_single_binary`, `swap_explicit`, `find_binary_in_extracted`, `is_dir_writable`, `check_install_dir_writable`, `spawn_new_process`, `spawn_new_process_with_args`, `restart_process`, `restart_process_with_args`.
- **Cleanup (`cleanup`)**: `cleanup_old_binaries`, `cleanup_old_binaries_with_log`, `cleanup_old_files_in_dir`, `cleanup_old_files_in_dir_with_retry`, `cleanup_staging_dir`, `cleanup_staging_dir_at`.
- **Logging (`log`)**: `append_log`, `append_log_with_limit`, `LogLevel`, `DEFAULT_MAX_LOG_BYTES` (256 KiB size rotation).
- **Mocking (`mock`)**: `MockReleaseBuilder` for generating local mock ZIPs, SHA256SUMS, and test fixtures.
- **egui Titlebar UI (`egui_ui`, `auto_update` + `egui` features)**: `TitlebarUpdateController`, `TitlebarUpdateAction`, and `UpdateBadgeColors` for reusable titlebar update badges and confirmation dialogs.

#### 2.7.4 Dedicated Error Type (`MoultError`)
- Provides 14 variants (`Network`, `Http`, `Json`, `Io`, `Zip`, `ChecksumMismatch`, `ChecksumMissing`, `VersionParse`, `AssetNotFound`, `SwapFailed`, `AlreadyLatest`, `InvalidConfig`, `Cancelled`, `PermissionDenied`), aliased via `auto_update::Result<T>`.

---

### 2.8 Additional Submodule Specifications

- **Recent & Favorite Files (`fs::recent`, default)**: `RecentManager` provides MRU list updates, deduplication, max-entry trimming, favorite toggling, and persistence.
- **Safe ZIP Browsing & Extraction (`fs::archive`, `archive` feature)**: `list_zip_entries`, `read_zip_entry_bytes`, `sanitize_archive_entry_name`, and `ArchiveLimits` provide CP932 filename decoding, path-traversal sanitization, and Zip-Bomb size limits.
- **Diagnostics & Crash Logging (`diagnostics::panic_log`, default)**: `PanicLogConfig`, `install_panic_hook`, `install_panic_hook_with_callbacks`, `record_fatal_error`, and `format_utc_datetime_from_secs` provide crash/fatal log recording with file rotation.
- **Japanese Text Conversion (`text::ja_conv`, default)**: `convert_text` and `ConversionType` provide full/half-width, hiragana/katakana, and case conversions.
- **Migemo Incremental Search (`text::migemo`, `migemo` feature)**: `MigemoEngine` builds Japanese search regular expressions from romaji using built-in and SKK dictionaries with regex metacharacter escaping.
- **Windows IME Control (`desktop::ime`, default)**: `get_ime_open_status` and `set_ime_open_status` query and toggle IME state for the current process foreground window (safe stubs on non-Windows).
- **Window Bounds Persistence (`desktop::window_state`, `window_state` feature)**: `WindowState`, `WindowConstraints`, and `RectBounds` provide JSON persistence and multi-monitor off-screen safety recovery.
- **Windows Shell Integration (`desktop::shell_integration`, `windows_shell` feature)**: `ShellAppConfig` registers and unregisters Windows Explorer context menus and SendTo shortcuts.
- **Japanese Holidays (`calendar::jp_holidays`, `calendar` feature)**: `HolidayConfig`, `calculate_holidays`, `validate_and_parse_config`, and `DEFAULT_JP_HOLIDAYS_JSON` compute Japanese national holidays (fixed, Happy Monday, Imperial birthdays, equinoxes, substitute/national holidays, and yearly overrides).
- **Retryable Single Instance Guard (`desktop::acquire_single_instance_with_retry`, `windows_desktop` feature)**: Acquires the Named Mutex guard with bounded retry polling for smooth post-update restarts.

