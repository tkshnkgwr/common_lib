# システム構成図・データフロー (DIAGRAM.md) - common_lib

[English](../en/DIAGRAM.md) | **日本語版**

`common_lib` のモジュール構成、二重起動防止シーケンス、差分計算のデータフロー、および脱皮型自己更新（`auto_update`）のシーケンスを示すダイアグラムです。

---

## 1. モジュールおよび API 構成

```mermaid
graph TD
    subgraph common_lib
        direction TB
        lib["lib.rs (ルート)"]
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

    lib -->|"モジュール公開 / 再エクスポート"| encoding
    lib -->|"モジュール公開 / 再エクスポート"| fs
    lib -->|"モジュール公開 / 再エクスポート"| diagnostics
    lib -->|"モジュール公開 / 再エクスポート"| crypto
    lib -->|"モジュール公開 / 再エクスポート"| desktop
    lib -->|"モジュール公開 / 再エクスポート"| text
    lib -->|"モジュール公開 / 再エクスポート"| error
    lib -->|"オプトイン公開 (calendar)"| calendar
    lib -->|"オプトイン公開 (auto_update)"| auto_update
    lib -->|"数値加算"| add["add"]

    encoding -->|"自動判定・変換"| enc_api["detect_encoding / detect_line_ending / to_utf8_lossy"]
    fs -->|"パス・アイコン・履歴・ZIP"| fs_api["expand_env_vars / normalize_path / get_file_icon / RecentManager / archive"]
    diagnostics -->|"クラッシュログ"| diag_api["PanicLogConfig / install_panic_hook / record_fatal_error"]
    crypto -->|"難読化・復号"| crypto_api["encrypt_data / decrypt_data / is_encrypted"]

    desktop -->|"二重起動・IME"| check_single_instance["check_single_instance / acquire_single_instance (_with_retry) / ime"]
    desktop -->|"オプトイン拡張"| desktop_ext["window_state / shell_integration / setup_japanese_fonts / ui_icons / show_toast"]

    text -->|"テキスト処理・変換・検索"| text_api["compute_diff / convert_text / MigemoEngine / count_occurrences / format_bytes / suggest_tags"]

    error -->|"独自エラー"| Error["Error enum / Result alias"]

    calendar -->|"祝日算出"| cal_api["calculate_holidays / validate_and_parse_config / HolidayConfig"]
    auto_update -->|"統合管理・UI"| UpdateManager["UpdateManager / UpdateConfig / UpdateStatus / egui_ui"]
    auto_update -->|"照会・検証・スワップ"| au_flow["check / download / swap / cleanup / log / mock"]
    auto_update -->|"専用エラー"| MoultError["MoultError enum"]
```

---

## 2. 二重起動防止シーケンス (デスクトップガード方式)

Windows環境下での `acquire_single_instance` を用いた二重起動防止のライフサイクルです。

```mermaid
sequenceDiagram
    autonumber
    participant App as アプリケーション
    participant Lib as common_lib (desktop)
    participant OS as OS (Windows Kernel)

    App->>Lib: acquire_single_instance(mutex_name)
    Lib->>OS: CreateMutexW(mutex_name)
    
    alt 新規起動 (Mutexの作成に成功)
        OS-->>Lib: 有効なハンドル
        Lib-->>App: Some(SingleInstanceGuard)
        Note over App: アプリケーションの通常実行
        
        App->>Lib: ガードオブジェクトのDrop (スコープアウト)
        Lib->>OS: CloseHandle(handle)
        Note over OS: Mutexリソース解放
    else 二重起動 (すでに同じMutexが存在)
        OS-->>Lib: ERROR_ALREADY_EXISTS
        Lib->>OS: CloseHandle(handle)
        Lib-->>App: None
        Note over App: 起動処理を中止して終了
    end
```

---

## 3. 差分計算 (LCS) データフロー

`compute_diff` における、2つのテキスト（行単位）から差分結果を得るまでの処理フローです。

```mermaid
graph TD
    old["old_text (元テキスト)"] --> split_old["行分割 (old_lines)"]
    new["new_text (新テキスト)"] --> split_new["行分割 (new_lines)"]
    
    split_old --> dp["LCS DPテーブル構築<br/>dp[i][j] 計算"]
    split_new --> dp
    
    dp --> backtrack["バックトラック処理<br/>(i, j のポインタ走査)"]
    
    backtrack -->|"一致"| unchanged["DiffType::Unchanged<br/>(既存の行)"]
    backtrack -->|"新テキスト側のみ"| added["DiffType::Added<br/>(追加行)"]
    track_del["元テキスト側のみ"] -->|"元テキスト側のみ"| removed["DiffType::Removed<br/>(削除行)"]
    backtrack -.-> track_del
    
    unchanged --> merge["結果ベクタへの格納 (Vec&lt;DiffPart&gt;)"]
    added --> merge
    removed --> merge
    
    merge --> out["最終出力"]
```

---

## 4. 脱皮型自己更新 (`auto_update`) シーケンス

`UpdateManager` を用いた GitHub Releases 照会から SHA-256 検証、インプレース・リネーム＆スワップ、再起動、および次回起動時のクリーンアップまでの流れです。

```mermaid
sequenceDiagram
    autonumber
    participant App as アプリケーション
    participant Mgr as UpdateManager
    participant GH as GitHub Releases API
    participant FS as ファイルシステム

    App->>Mgr: cleanup_old_binaries() (起動時)
    Mgr->>FS: *.old および一時ステージング残骸を削除

    App->>Mgr: check(force)
    Mgr->>GH: 最新リリース照会 (ETag / TTL キャッシュ対応)
    GH-->>Mgr: ReleaseInfo + AssetInfo + SHA256 アセット
    Mgr-->>App: UpdateCheckResult::UpdateAvailable

    App->>Mgr: download(release, target_asset, sha256_asset, None)
    Mgr->>GH: チェックサム取得 & アーカイブをストリーミングDL
    Mgr->>FS: SHA-256 検証成功後に一時ディレクトリへ ZIP 展開
    Mgr-->>App: staging_dir (Status: ReadyToApply)

    App->>Mgr: apply_and_restart(staging_dir)
    Mgr->>FS: 実行中バイナリを *.old へリネーム & 新バイナリを配置
    Mgr->>App: 新プロセスを起動し現プロセスを終了
```
