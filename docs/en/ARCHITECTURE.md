# Architecture Specification (ARCHITECTURE.md) - common_lib

**English** | [日本語版](../ja/ARCHITECTURE.md)

This document describes the overall system architecture, directory structure, tech stack, data flows, and design rationale of the `common_lib` project.

---

## 1. System Overview & Objectives

`common_lib` is a highly reusable utility library written in Rust, designed to be shared across multiple desktop and command-line applications.

### Primary Objectives
- **Desktop Application Reliability**: Provide a unified and safe mechanism for single-instance application control on Windows environments.
- **Consolidated Text Processing**: Consolidate common text operations (line-by-line diff using LCS, case-insensitive word counting, human-readable byte formatting, and tag suggestion scoring) into a fast, reliable library.
- **Robustness**: Utilize Rust's strong type system and strict error handling to guarantee safe and predictable behavior.

---

## 2. Technology Stack

This project is built with minimal, highly reliable external dependencies.

- **Core Language**: Rust (Edition 2024)
- **Key Dependencies**:
  - `encoding_rs = "0.8"`
    - Fast and reliable detection and decoding for UTF-8, Shift_JIS, and EUC-JP.
  - `serde = { version = "1.0", features = ["derive"] }`
    - Used for serialization and deserialization of diff results and enum definitions.
  - `egui = { version = "0.38", optional = true }`
    - Opt-in dependency for automatic system Japanese font registration in `egui`.
  - `notify-rust = { version = "4", optional = true }`
    - Opt-in dependency for sending native Windows desktop toast notifications.
  - `regex = { version = "1.11", optional = true }`
    - Opt-in dependency for Japanese Migemo incremental search regex construction (`migemo` feature).
  - `ureq = { version = "3.6", features = ["json", "platform-verifier", "win-system-proxy"], optional = true }` / `zip = { version = "9.9", default-features = false, features = ["deflate"], optional = true }` / `sha2 = { version = "0.11", optional = true }` / `semver = { version = "1.0", optional = true }` / `serde_json = { version = "1.0", optional = true }` / `thiserror = { version = "2", optional = true }`
    - Opt-in dependencies for `auto_update` (and `zip` for `archive`, `serde_json` for `window_state` / `calendar`): GitHub Releases API queries, downloads, SHA-256 verification, safe ZIP extraction, SemVer comparison, JSON persistence/holiday parsing, and dedicated error definitions (`MoultError`).
  - `windows = { version = "0.62.2", features = ["Win32_System_Threading", "Win32_Foundation", "Win32_Security", "Win32_UI_WindowsAndMessaging", "Win32_System_Diagnostics_Debug"] }` / `winreg = { version = "0.56", optional = true }`
    - Target-specific Windows dependencies for Named Mutexes, `MessageBeep`, IME control, and Windows shell registry integration (`windows_shell` feature).
- **Dev-Dependencies**:
  - `tempfile = "3.14"`
    - Temporary directories and files for unit tests (such as `auto_update` swap and cleanup tests).
  - `criterion = { version = "0.5", features = ["html_reports"] }`
    - Performance benchmarking and HTML report generation for `compute_diff` (`benches/text_diff.rs`) and `detect_encoding` (`benches/encoding.rs`).

---

## 3. Architecture & Directory Structure Rationale

The project adopts standard Cargo library conventions, with clear documentation and AI guidelines:

```text
common_lib/
├── .agents/
│   ├── AGENTS.md           # Instructions for AI Agents
│   └── skills/             # Skills definitions for AI Agents
├── .github/
│   └── workflows/
│       ├── ci.yml          # CI/CD Automation
│       └── release.yml     # Release Automation
├── benches/                # Criterion Performance Benchmarks
│   ├── encoding.rs         # Encoding detection benchmark
│   └── text_diff.rs        # LCS diff computation benchmark
├── docs/                   # Multilingual documentation
│   ├── en/                 # English documentation
│   └── ja/                 # Japanese documentation
│       ├── ARCHITECTURE.md # Architecture Specification (this document)
│       ├── CHANGELOG.md    # Changelog
│       ├── CONTRIBUTING.md # Contributing Guidelines
│       ├── DIAGRAM.md      # System Diagrams & Flowcharts
│       ├── EXAMPLES.md     # Advanced Examples & Cookbook
│       ├── FOOTPRINTS.md   # Performance & Resource Footprints
│       ├── INSTRUCTIONS.md # AI Coding Instructions
│       ├── RELEASE.md      # Release Manual
│       ├── SECURITY.md     # Security Policy
│       ├── SPEC.md         # Functional Specification
│       ├── TESTING.md      # Testing Guide
│       ├── TODO.md         # Roadmap & Todo
│       └── UI_ICONS.md     # Monochrome Vector Line Icons Catalog (85 icons)
├── src/                    # Source code
│   ├── auto_update/        # Self-update & in-place swap engine (auto_update feature)
│   │   ├── check.rs        # GitHub Releases API query, ETag/TTL cache, SemVer comparison
│   │   ├── cleanup.rs      # Startup cleanup for *.old binaries and staging remnants
│   │   ├── config.rs       # UpdateConfig builder and platform asset filter
│   │   ├── download.rs     # Streaming download, SHA-256 verification, ZIP extraction
│   │   ├── egui_ui.rs      # egui titlebar update badge & dialog UI (auto_update + egui)
│   │   ├── error.rs        # Dedicated error type (MoultError)
│   │   ├── log.rs          # UTC timestamped, size-rotated logging
│   │   ├── mock.rs         # Local mock release builder for testing
│   │   ├── mod.rs          # UpdateManager / UpdateStatus facade & re-exports
│   │   └── swap.rs         # Windows in-place rename & swap, pair binary sync, restart
│   ├── calendar/                # Japanese holiday calculation engine (calendar feature)
│   │   ├── default_jp_holidays.json # Built-in holiday rules JSON
│   │   ├── jp_holidays.rs       # Holiday calculation & config validation
│   │   └── mod.rs               # calendar module definition & re-exports
│   ├── crypto.rs           # Lightweight data encryption & decryption
│   ├── desktop.rs          # Single instance locks & desktop aggregation
│   ├── desktop/
│   │   ├── font.rs              # egui Japanese font setup (egui feature)
│   │   ├── ime.rs               # Windows IME ON/OFF control
│   │   ├── shell_integration.rs # Windows context menu & SendTo (windows_shell feature)
│   │   ├── toast.rs             # Windows toast notifications & sounds (toast feature)
│   │   ├── ui_icons.rs          # egui monochrome vector line icons & UI widgets (egui feature)
│   │   └── window_state.rs      # Window bounds persistence & guard (window_state feature)
│   ├── diagnostics/
│   │   ├── mod.rs               # diagnostics module definition & re-exports
│   │   └── panic_log.rs         # Panic & fatal error log hook & rotation
│   ├── encoding.rs              # Encoding & line ending detection/decoding
│   ├── error.rs                 # Common Error and Result types
│   ├── fs/
│   │   ├── archive.rs           # Safe ZIP archive browsing & extraction (archive feature)
│   │   ├── icon.rs              # File & directory emoji icon mapping
│   │   ├── mod.rs               # fs module definition & re-exports
│   │   ├── path.rs              # Env var expansion & path normalization
│   │   └── recent.rs            # Most Recently Used (MRU) & favorite manager
│   ├── lib.rs                   # Crate root (API re-exports)
│   ├── text.rs                  # Platform-agnostic text utilities
│   └── text/
│       ├── dict/                # Built-in Migemo dictionary data
│       ├── ja_conv.rs           # Japanese full/half-width, kana, case conversion
│       └── migemo.rs            # Romaji-to-Japanese regex builder (migemo feature)
├── .gitattributes               # Line ending normalization rules (LF)
├── CLAUDE.md                    # Priority rules for Claude
├── Cargo.toml                   # Package manifest
├── GEMINI.md                    # Priority rules for Gemini
├── LICENSE                      # GPL-3.0-or-later license
├── README.md                    # English project overview
├── README_JA.md                 # Japanese project overview
└── RULES.md                     # Shared development rules
```

### Design Principles
- **Multilingual & Decoupled Documentation**: Facilitates maintenance alongside code changes by keeping synchronized documentation under `docs/en/` and `docs/ja/`.
- **Loose Coupling**: Keeps platform-dependent logic (`desktop`) separate from pure Rust utilities (`encoding`, `fs`, `crypto`, `text`).
- **Feature Flag Optimization**: CLI tools avoid heavy GUI, HTTP, and ZIP dependencies via opt-in features (`egui`, `toast`, `auto_update`, `full`).
- **Platform Abstraction**: Modules with platform-specific code (`desktop`) provide fallback dummy implementations for non-Windows platforms so that cross-platform builds and testing never break.

---

## 4. Data Flow & Inter-module Communication

Core modules (`encoding`, `fs`, `desktop`, `crypto`, `text`) interact through common error handling provided by `error`.

### 4.1 Module Relationship Diagram

```mermaid
graph TD
    Client[Client Application] -->|Import API| Lib[lib.rs]
    Lib -->|Re-export| Encoding[encoding::detect_encoding / to_utf8_lossy]
    Lib -->|Re-export| Fs["fs::path / icon / recent / archive"]
    Lib -->|Re-export| Desktop["desktop::single_instance / ime / window_state / shell / font / toast"]
    Lib -->|Re-export| Diag["diagnostics::panic_log"]
    Lib -->|Re-export| Crypto["crypto::encrypt_data / decrypt_data"]
    Lib -->|Re-export| Text["text::compute_diff / ja_conv / migemo / etc."]
    Lib -->|Re-export| ErrorMod[error::Error / Result]
    Lib -->|Opt-in Module| Calendar["calendar::jp_holidays"]
    Lib -->|Opt-in Module| AutoUpdate["auto_update::UpdateManager / egui_ui / check / download / swap / cleanup"]

    Desktop -.->|Returns Error| ErrorMod
    Encoding -.->|Error-free/Lossy Conversion| Lib
    Fs -.->|Error-free/Logical Norm| Lib
    Crypto -.->|Returns Result| ErrorMod
    AutoUpdate -.->|Dedicated Error| MoultErr[auto_update::MoultError]
    
    style Lib fill:#f9f,stroke:#333,stroke-width:2px
    style ErrorMod fill:#bbf,stroke:#333,stroke-width:1px
    style MoultErr fill:#bbf,stroke:#333,stroke-width:1px
```

### 4.2 Single Instance Execution Sequence (Named Mutex)

The process lifecycle for single instance execution control via `CreateMutexW` on Windows:

```mermaid
sequenceDiagram
    autonumber
    actor App as Client Application
    participant Lib as common_lib (desktop)
    participant WinAPI as Windows OS (CreateMutexW)

    App->>Lib: acquire_single_instance("MutexName")
    Lib->>WinAPI: CreateMutexW(..., "MutexName")
    alt Mutex Creation Succeeded (No other instance)
        WinAPI-->>Lib: Valid HANDLE
        Lib-->>App: Some(SingleInstanceGuard)
        Note over App: Continue App execution (Hold guard)
    else Mutex Already Exists (Duplicate detected)
        WinAPI-->>Lib: ERROR_ALREADY_EXISTS
        Lib->>WinAPI: CloseHandle(HANDLE)
        Lib-->>App: None
        Note over App: Exit application immediately
    end

    alt App Exit / Guard Dropped
        App->>Lib: SingleInstanceGuard::drop()
        Lib->>WinAPI: CloseHandle(HANDLE)
        Note over WinAPI: Mutex resource released
    end
```

### 4.3 Text Processing Data Flow (e.g. Tag Suggestions)

```mermaid
graph LR
    Input[Input: Title, Content, Description] --> Filter[1. Exclude current_tags]
    Filter --> Scorer[2. Calculate occurrences via count_occurrences]
    Scorer --> Weight[3. Apply 2x weight to Title occurrences]
    Weight --> Sorter[4. Sort descending & take top 5]
    Sorter --> Output[Output: Suggested Tags & Scores]
```
