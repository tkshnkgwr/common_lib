# System Diagrams (DIAGRAM.md) - common_lib

**English** | [日本語版](../ja/DIAGRAM.md)

Diagrams showing the module structure, single-instance execution sequence, diff calculation data flow, and self-update (`auto_update`) sequence of `common_lib`.

---

## 1. Module and API Structure

```mermaid
graph TD
    subgraph common_lib
        direction TB
        lib["lib.rs (Root)"]
        encoding["encoding.rs"]
        fs["fs/ (path, icon, recent, archive)"]
        diagnostics["diagnostics/ (panic_log)"]
        crypto["crypto.rs"]
        desktop["desktop/ (ime, window_state, shell, font, toast)"]
        text["text/ (diff, ja_conv, migemo)"]
        error["error.rs"]
        calendar["calendar/ (jp_holidays, feature)"]
        auto_update["auto_update/ (feature, egui_ui)"]
    end

    lib -->|"Expose / Re-export"| encoding
    lib -->|"Expose / Re-export"| fs
    lib -->|"Expose / Re-export"| diagnostics
    lib -->|"Expose / Re-export"| crypto
    lib -->|"Expose / Re-export"| desktop
    lib -->|"Expose / Re-export"| text
    lib -->|"Expose / Re-export"| error
    lib -->|"Opt-in (calendar)"| calendar
    lib -->|"Opt-in (auto_update)"| auto_update
    lib -->|"Numeric Addition"| add["add"]

    encoding -->|"Detect / Decode"| enc_api["detect_encoding / detect_line_ending / to_utf8_lossy"]
    fs -->|"Path / Icon / MRU / ZIP"| fs_api["expand_env_vars / normalize_path / get_file_icon / RecentManager / archive"]
    diagnostics -->|"Crash Logging"| diag_api["PanicLogConfig / install_panic_hook / record_fatal_error"]
    crypto -->|"Obfuscate / Decrypt"| crypto_api["encrypt_data / decrypt_data / is_encrypted"]

    desktop -->|"Single Instance / IME"| check_single_instance["check_single_instance / acquire_single_instance (_with_retry) / ime"]
    desktop -->|"Opt-in Extensions"| desktop_ext["window_state / shell_integration / setup_japanese_fonts / ui_icons / show_toast"]

    text -->|"Text / Convert / Search"| text_api["compute_diff / convert_text / MigemoEngine / count_occurrences / format_bytes / suggest_tags"]

    error -->|"Custom Error"| Error["Error enum / Result alias"]

    calendar -->|"JP Holidays"| cal_api["calculate_holidays / validate_and_parse_config / HolidayConfig"]
    auto_update -->|"Facade & UI"| UpdateManager["UpdateManager / UpdateConfig / UpdateStatus / egui_ui"]
    auto_update -->|"Pipeline"| au_flow["check / download / swap / cleanup / log / mock"]
    auto_update -->|"Dedicated Error"| MoultError["MoultError enum"]
```

---

## 2. Single Instance Execution Sequence (Desktop Guard Mode)

The lifecycle of single instance execution guard using `acquire_single_instance` on Windows:

```mermaid
sequenceDiagram
    autonumber
    participant App as Application
    participant Lib as common_lib (desktop)
    participant OS as OS (Windows Kernel)

    App->>Lib: acquire_single_instance(mutex_name)
    Lib->>OS: CreateMutexW(mutex_name)
    
    alt Fresh Launch (Mutex creation succeeded)
        OS-->>Lib: Valid Handle
        Lib-->>App: Some(SingleInstanceGuard)
        Note over App: Normal application execution
        
        App->>Lib: Guard Object Dropped (Out of Scope)
        Lib->>OS: CloseHandle(handle)
        Note over OS: Mutex Resource Released
    else Duplicate Launch (Mutex already exists)
        OS-->>Lib: ERROR_ALREADY_EXISTS
        Lib->>OS: CloseHandle(handle)
        Lib-->>App: None
        Note over App: Abort launch and exit
    end
```

---

## 3. Text Diff (LCS) Data Flow

The processing flow for `compute_diff` to extract line-by-line diffs:

```mermaid
graph TD
    old["old_text"] --> split_old["Split Lines (old_lines)"]
    new["new_text"] --> split_new["Split Lines (new_lines)"]
    
    split_old --> dp["Build LCS DP Table<br/>Calculate dp[i][j]"]
    split_new --> dp
    
    dp --> backtrack["Backtrack Path<br/>(Traverse i, j pointers)"]
    
    backtrack -->|"Match"| unchanged["DiffType::Unchanged"]
    backtrack -->|"New text only"| added["DiffType::Added"]
    track_del["Old text only"] -->|"Old text only"| removed["DiffType::Removed"]
    backtrack -.-> track_del
    
    unchanged --> merge["Collect to Result Vector (Vec&lt;DiffPart&gt;)"]
    added --> merge
    removed --> merge
    
    merge --> out["Final Output"]
```

---

## 4. Self-Update (`auto_update`) Sequence

The end-to-end lifecycle using `UpdateManager`: GitHub Releases query, SHA-256 verification, in-place rename & swap, process restart, and cleanup on next launch.

```mermaid
sequenceDiagram
    autonumber
    participant App as Application
    participant Mgr as UpdateManager
    participant GH as GitHub Releases API
    participant FS as Filesystem

    App->>Mgr: cleanup_old_binaries() (at startup)
    Mgr->>FS: Remove *.old binaries and staging remnants

    App->>Mgr: check(force)
    Mgr->>GH: Query latest release (ETag / TTL cache)
    GH-->>Mgr: ReleaseInfo + AssetInfo + SHA256 asset
    Mgr-->>App: UpdateCheckResult::UpdateAvailable

    App->>Mgr: download(release, target_asset, sha256_asset, None)
    Mgr->>GH: Fetch checksum & stream archive download
    Mgr->>FS: Verify SHA-256 and extract ZIP to staging dir
    Mgr-->>App: staging_dir (Status: ReadyToApply)

    App->>Mgr: apply_and_restart(staging_dir)
    Mgr->>FS: Rename running binary to *.old & copy new binary
    Mgr->>App: Spawn updated process and exit current process
```
