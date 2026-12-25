# 機能仕様書 (SPEC.md) - common_lib

[English](../en/SPEC.md) | **日本語版**

`common_lib` は、自作アプリ群（全16ツール）で共有されるRust製コア基盤ライブラリです。文字コード・改行自動判定、テキスト差分計算、環境変数展開・パス正規化、暗号化、ファイル絵文字アイコン判定などの共通コア機能と、オプトインで利用可能な拡張機能（egui 日本語フォント設定、Windows トースト通知・効果音、二重起動防止、GitHub Releases 連携の脱皮型自己更新）を提供します。

---

## 1. 対象プラットフォームと依存関係

### 対象OS
- **Windows** (二重起動防止、Windows トースト通知、システム効果音、システムフォント探索等)
- **Linux / macOS** (コア機能はクロスプラットフォームで完全動作。GUIフォント探索も各OS標準パスに対応)

### Rust エディション
- Rust 2024

### 依存クレート (Dependencies)
- `encoding_rs = "0.8"` (文字コード判定・デコード用コア依存)
- `serde = { version = "1.0", features = ["derive"] }` (差分計算結果やEnumのシリアライズ用)
- `egui = { version = "0.38", optional = true }` (GUI日本語フォント設定用オプトイン)
- `notify-rust = { version = "4", optional = true }` (Windowsトースト通知用オプトイン)
- `regex = { version = "1.11", optional = true }` (`migemo` 正規表現検索クエリ構築用オプトイン)
- `ureq = { version = "3.6", features = ["json", "platform-verifier", "win-system-proxy"], optional = true }` (`auto_update` HTTP/TLS通信用オプトイン)
- `zip = { version = "9.9", default-features = false, features = ["deflate"], optional = true }` (`archive` / `auto_update` ZIP展開用オプトイン)
- `sha2 = { version = "0.11", optional = true }` (`auto_update` SHA-256 チェックサム検証用オプトイン)
- `semver = { version = "1.0", optional = true }` (`auto_update` バージョン比較用オプトイン)
- `serde_json = { version = "1.0", optional = true }` (`window_state` / `calendar` / `auto_update` JSON解析・永続化用オプトイン)
- `thiserror = { version = "2", optional = true }` (`auto_update` エラー型定義用オプトイン)
- `[target.'cfg(target_os = "windows")'.dependencies]`
  - `windows = { version = "0.62.2", features = ["Win32_System_Threading", "Win32_Foundation", "Win32_Security", "Win32_UI_WindowsAndMessaging", "Win32_System_Diagnostics_Debug"] }`
  - `winreg = { version = "0.56", optional = true }` (`windows_shell` レジストリ操作用オプトイン)

### フィーチャー構成 (Features)

| フィーチャー      | デフォルト | 依存クレート                                               | 主な役割・提供機能                                                                                       |
| :---------------- | :--------- | :--------------------------------------------------------- | :------------------------------------------------------------------------------------------------------- |
| `default`         | 有効       | なし (コア)                                                | `encoding`, `fs` (基本+`recent`), `diagnostics`, `crypto`, `text` (+`ja_conv`), 基本 `desktop` (+`ime`)  |
| `windows_desktop` | 無効       | なし (Win32)                                               | RAII ガード方式の二重起動防止 (`acquire_single_instance`, `acquire_single_instance_with_retry`)          |
| `egui`            | 無効       | `egui`                                                     | egui 向け日本語フォント自動設定 (`setup_japanese_fonts`)・単色線画アイコン (`ui_icons`)                  |
| `toast`           | 無効       | `notify-rust`                                              | Windows デスクトップトースト通知 (`show_toast`)                                                          |
| `window_state`    | 無効       | `serde_json`                                               | ウィンドウ位置・サイズ永続化＆マルチモニタ画面外脱出防止ガード (`WindowState`)                           |
| `windows_shell`   | 無効       | `winreg`                                                   | Windows 右クリックメニュー＆SendTo 登録・解除 (`ShellAppConfig`)                                         |
| `archive`         | 無効       | `zip`                                                      | CP932対応・ZIPボム対策付き安全 ZIP 書庫一覧取得＆展開 (`fs::archive`)                                    |
| `migemo`          | 無効       | `regex`                                                    | ローマ字日本語インクリメンタル検索正規表現ビルダー (`MigemoEngine`)                                      |
| `calendar`        | 無効       | `serde_json`                                               | 日本の祝日算出エンジン・JSON設定バリデーション (`calendar::jp_holidays`)                                 |
| `auto_update`     | 無効       | `ureq`, `zip`, `sha2`, `semver`, `serde_json`, `thiserror` | GitHub Releases 照会・SHA-256検証・インプレース自己更新 (`auto_update`、+`egui` で `egui_ui` 有効)       |
| `full`            | 無効       | すべて                                                     | 上記すべてのオプトイン機能を一括有効化                                                                   |

---

## 2. 提供API仕様

### 2.1 文字コード・改行コードモジュール (`encoding`)

#### `fn detect_encoding(bytes: &[u8]) -> EncodingType`
- **説明**: 与えられたバイト列から文字コードを自動判定します。
- **判定順序**:
  1. UTF-8 BOM (`0xEF, 0xBB, 0xBF`)
  2. 制御文字（ヌル文字等）によるバイナリ検出 (`EncodingType::Unknown`)
  3. ASCII判定 (`0x7F` 以下) ➔ `EncodingType::Utf8`
  4. UTF-8マルチバイト文法適合チェック ➔ `EncodingType::Utf8`
  5. JIS区点範囲スコア比較および `encoding_rs` による Shift_JIS / EUC-JP の判別
- **戻り値**: [`EncodingType`] (`Utf8`, `Utf8Bom`, `ShiftJis`, `EucJp`, `Unknown`)

#### `fn detect_line_ending(bytes: &[u8]) -> LineEnding`
- **説明**: 与えられたバイト列から改行コードの種類を判定します。
- **戻り値**: [`LineEnding`] (`Lf`, `Crlf`, `Cr`, `Mixed`, `None`)

#### `fn to_utf8_lossy(bytes: &[u8]) -> String`
- **説明**: 文字コードを自動判別し、安全にUTF-8文字列に変換します。BOM付きUTF-8は自動でBOMを除去し、Shift_JISやEUC-JPもデコードします。不正バイト列でもパニックせず置換文字（`U+FFFD`）を用いて安全に変換します。

---

### 2.2 ファイルシステム・パスモジュール (`fs`)

#### 2.2.1 パス操作 (`fs::path`)

##### `fn expand_env_vars(path_str: &str) -> PathBuf`
- **説明**: パス文字列に含まれる環境変数およびチルダ記法を展開します。
- **対応構文**:
  - Windows 形式: `%USERPROFILE%`, `%APPDATA%`, `%TEMP%` 等
  - Unix 拡張形式: `${HOME}`, `${USER}` 等
  - Unix 形式: `$HOME`, `$USER` 等
  - チルダ記法: `~`, `~/path`, `~\path` (Windows では `USERPROFILE`、Unix では `HOME` を展開)
- **挙動**: 未定義の環境変数は展開せずそのまま保持します。前後の引用符や空白は自動トリムされます。

##### `fn normalize_path(path: &Path) -> PathBuf`
- **説明**: ファイルシステムに一切アクセスせず、パスの論理コンポーネントをクリーンアップします。
- **挙動**: `.`（カレント参照）を除去し、`..`（親参照）を論理的に解決します。存在しないファイルパスでも高速に動作します。

#### 2.2.2 アイコン判定 (`fs::icon`)

##### `fn get_file_icon(path: &Path) -> &'static str`
- **説明**: ファイル名や拡張子に応じて最適な絵文字アイコンを返します。
- **例**: `.rs` ➔ 🦀, `.md` ➔ 📝, `.xlsx` ➔ 📊, `.pdf` ➔ 📕, `Cargo.toml` ➔ 📦, `Cargo.lock` ➔ 🔒, `.env` ➔ 🔑, `.gitignore` ➔ 🙈, `Dockerfile` ➔ 🐳, `Makefile` ➔ 🛠。未知のファイルは 📄。

##### `fn get_dir_icon(path: &Path) -> &'static str`
- **説明**: ディレクトリ名に応じて最適な絵文字アイコンを返します。
- **例**: `src` ➔ 📂, `tests` ➔ 🧪, `target` ➔ 🔨, `node_modules` ➔ 📦, `.git` ➔ 🐙, `docs` ➔ 📚, `.vscode` ➔ 💡, `assets` ➔ 🖼。未知のディレクトリは 📁。

##### `fn get_icon(path: &Path, is_directory: bool) -> &'static str`
- **説明**: ディレクトリフラグに応じて `get_dir_icon` または `get_file_icon` を呼び出します。

---

### 2.3 デスクトップモジュール (`desktop`)

#### 2.3.1 二重起動防止機能

##### `fn check_single_instance(mutex_name: &str, app_name: &str) -> crate::Result<()>`
- **説明**: 指定された名前の Named Mutex を用いてアプリの二重起動をチェックします。
- **プラットフォーム**: Windows環境のみ有効。非Windows環境では `Ok(())` を返します。

##### `fn acquire_single_instance(mutex_name: &str) -> Option<SingleInstanceGuard>`
- **説明**: `windows_desktop` フィーチャー有効時、Named Mutex を保持するガードオブジェクトを取得します。ガードがドロップされると Mutex が自動解放されます。

#### 2.3.2 egui 日本語フォント設定 (`desktop::font`, `egui` feature)

##### `fn setup_japanese_fonts(ctx: &egui::Context) -> bool`
- **説明**: Windows（メイリオ、游ゴシック、MSゴシック等）、macOS（ヒラギノ等）、Linux（Noto Sans CJK等）のシステム日本語フォントを自動探索し、`egui::Context` の Proportional および Monospace のフォールバックに登録します。明朝系フォントも検出した場合は `serif` ファミリとして登録します。
- **戻り値**: 登録に成功した場合は `true`、見つからなかった場合は `false`。

#### 2.3.3 egui 単色線画ベクターアイコン (`desktop::ui_icons`, `egui` feature)

外部画像や SVG 依存を使わず、`egui::Painter` の基本図形プリミティブのみで OS・フォント非依存かつ高 DPI 対応の単色アウトラインアイコン（全 85 種）を描画します。全 85 種の詳細・モチーフ一覧は [UI_ICONS.md](./UI_ICONS.md) を参照してください。

##### `enum UiIcon` (`#[non_exhaustive]`)
- **カテゴリ（全 85 バリアント）**:
  - ファイル・ツリー・検索 (`Folder`, `FolderOpen`, `FileText`, `FilePlus`, `Search`, `ZoomIn`, `ZoomOut`, `Outline`, `Filter`, `Sort`)
  - レイアウト・ウィンドウ (`Sidebar { active }`, `Minimap { active }`, `Maximize`, `Minimize`, `Pin`, `CollapseAll`)
  - ナビゲーション・矢印 (`ArrowUp/Down/Left/Right`, `ChevronUp/Down/Left/Right`, `SwapHorizontal`, `Home`, `Menu`, `MoreHorizontal`, `MoreVertical`, `ExternalLink`)
  - 編集・操作・転送 (`Pencil`, `Copy`, `Scissors`, `Clipboard`, `SelectAll`, `Save`, `Trash`, `Plus`, `Minus`, `Close`, `Undo`, `Redo`, `Download`, `Upload`, `Refresh`, `Sync`, `Printer`)
  - ステータス・通知・ヘルプ (`Check`, `CheckCircle`, `XCircle`, `Info`, `HelpCircle`, `AlertTriangle`, `Bell`, `Lightbulb`, `Sparkles`)
  - 設定・表示・テーマ (`Gear`, `Sliders`, `Wrench`, `Keyboard`, `Eye`, `EyeOff`, `Sun`, `Moon`, `Lock`, `Unlock`, `Zap`)
  - メディア・タイマー (`Play`, `Pause`, `Stop`, `SkipForward`, `VolumeOn`, `VolumeMuted`, `Stopwatch`, `Clock`)
  - 開発・ユーティリティ (`GitBranch`, `Diagram`, `Package`, `Cloud`, `Link`, `Terminal`, `Calendar`, `Star`, `Bookmark`, `Tag`)

##### 提供関数
- `fn paint_ui_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32)`: 指定矩形内に単色線画アイコンを描画（線幅はサイズに応じて `1.1px〜1.8px` に自動調整）。
- `fn ui_icon(ui: &mut egui::Ui, icon: UiIcon, size: f32, color: Color32) -> egui::Response`: 指定サイズのアイコンウィジェットを配置。
- `fn ui_icon_heading(ui: &mut egui::Ui, icon: UiIcon, title: &str)`: アイコン付き見出し（`ui.heading` 相当）を描画。
- `fn ui_icon_button(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response`: アイコン付き標準ボタン（`label` が空文字ならアイコンのみのコンパクトボタン）。
- `fn ui_icon_button_colored(ui: &mut egui::Ui, icon: UiIcon, label: &str, bg_override: Option<Color32>, fg_override: Option<Color32>) -> egui::Response`: 任意の背景色・前景色指定付きアイコンボタン。
- `fn ui_icon_selectable(ui: &mut egui::Ui, selected: bool, icon: UiIcon, label: &str) -> egui::Response`: タブ・トグル・設定カテゴリ用の選択可能アイコン付きラベル。

#### 2.3.4 Windows トースト通知 ＆ 効果音 (`desktop::toast`)

##### `fn show_toast(title: &str, message: &str) -> crate::Result<()>`
- **説明**: `toast` フィーチャー有効時、`notify-rust` を通じて Windows ネイティブのトースト通知を表示します。フィーチャー無効時はエラーを返します。

##### `fn play_system_sound(sound_type: SoundType)`
- **説明**: Win32 API `MessageBeep` を呼び出してシステム通知音を再生します（非Windows環境では端末ベル文字を出力）。
- **`SoundType`**: `Ok` (`MB_OK`), `Info` (`MB_ICONASTERISK`), `Warning` (`MB_ICONEXCLAMATION`), `Error` (`MB_ICONHAND`), `Question` (`MB_ICONQUESTION`)。

---

### 2.4 暗号化モジュール (`crypto`)

#### `fn encrypt_data(plain_text: &str, key: &str) -> String`
- **説明**: プレーンテキストを文字列キーによるXOR暗号化およびBase64エンコードし、暗号文を返します。

#### `fn decrypt_data(encrypted_text: &str, key: &str) -> Result<String, String>`
- **説明**: 暗号化されたBase64文字列をデコードし、キーによるXOR復号を行って元の文字列を復元します。

#### `fn is_encrypted(text: &str) -> bool`
- **説明**: 与えられた文字列が暗号化形式（Base64形式の有効な文字列）であるかを簡易検証します。

---

### 2.5 テキスト処理モジュール (`text`)

#### `fn compute_diff(old_text: &str, new_text: &str) -> Vec<DiffPart>`
- **説明**: 2つのテキストを行単位で比較し、LCS（最長共通部分列）動的計画法を用いて差分結果（追加、削除、変更なし）を返します。

#### `fn count_occurrences(text: &str, word: &str) -> usize`
- **説明**: テキスト内で指定単語（大文字小文字無視）の出現回数をカウントします。

#### `fn format_bytes(bytes: u64) -> String`
- **説明**: バイト数を人間が読みやすい形式（`1.0K`, `2.3M`, `4.5G`, `999B`）に変換します。

#### `fn suggest_tags(title: &str, content: &str, description: &str, candidate_tags: &[String], current_tags: &[String]) -> Vec<(String, usize)>`
- **説明**: テキスト内の単語出現頻度（タイトル出現は重み2倍）を計算し、上位5件の推奨タグを返します。

---

### 2.6 エラーハンドリング仕様 (`error`)

#### 独自エラー型 `Error`
```rust
#[derive(Debug)]
pub enum Error {
    /// Mutex の作成に失敗したエラー
    MutexCreation(String),
    /// 二重起動が検出されたエラー
    AlreadyRunning(String),
    /// トースト通知の送信に失敗したエラー
    Toast(String),
    /// 入出力・ファイル操作に関するエラー
    Io(String),
    /// シリアライズ／デシリアライズに関するエラー
    Serialization(String),
}
```

- `std::error::Error`, `std::fmt::Display`, および `From<std::io::Error>` を実装。
- `Result<T>` は `std::result::Result<T, Error>` のエイリアス。

---

### 2.7 自動アップデートモジュール (`auto_update`, `auto_update` feature)

GitHub Releases 連携の脱皮型自己更新＆Windows インプレース・スワップエンジンを提供します。

#### 2.7.1 高レベルファサード (`UpdateManager` / `UpdateStatus`)
- **`UpdateManager::new(config: UpdateConfig) -> Self`**: 設定を保持し、`UpdateStatus::Idle` で初期化します。
- **`check(&self, force: bool) -> auto_update::Result<UpdateCheckResult>`**: GitHub Releases を照会し、ステータスを `Checking` ➔ `UpToDate` / `UpdateAvailable` / `Failed` へ遷移させます。
- **`download(&self, release, target_asset, sha256_asset, staging_parent) -> auto_update::Result<PathBuf>`**: ストリーミングダウンロード・SHA-256 検証・ZIP 展開を実行し、`Downloading` ➔ `ReadyToApply` へ遷移させます。`cancel_download()` による中断に対応します。
- **`apply(&self, staging_dir: &Path) -> auto_update::Result<()>`**: 実行中バイナリを `.old` へリネームして新バイナリを配置します（ペアバイナリ設定時は同時同期）。
- **`apply_and_restart(&self, staging_dir: &Path)` / `apply_and_restart_with_args(&self, staging_dir: &Path, args: &[OsString])`**: スワップ適用後、新プロセスを起動して自プロセスを終了します。
- **`update_runtime_options(...)` / `status()` / `status_handle()`**: 実行時の設定オーバーライド（キャッシュTTL・プレリリース・スキップバージョン）および UI スレッド向けの状態監視ハンドルを提供します。

#### 2.7.2 設定ビルダー (`UpdateConfig`)
- **`UpdateConfig::new(repo_owner, repo_name, current_version, target_bin_name)`**: 既定値（`cache_ttl_secs = 86400`, `require_checksum = true`, `include_prerelease = false`, `max_retries = 2`）で設定を生成します。
- ビルダーメソッド: `with_pair_bin`, `with_asset_filter`, `with_cache_dir`, `with_cache_ttl_secs`, `with_require_checksum`, `with_api_base_url`, `with_include_prerelease`, `with_skipped_version`, `with_max_retries`, `with_log_path`。
- **`default_platform_asset_filter() -> String`**: 実行環境の OS・アーキテクチャから標準フィルタ（例: `"windows-x86_64"`）を生成します。

#### 2.7.3 低レベル API・補助機能
- **照会 (`check`)**: `check_for_update`, `fetch_latest_release_from_github`, `ReleaseInfo`, `AssetInfo`, `UpdateCheckResult`。ETag / TTL キャッシュおよび一時的通信エラーのリトライに対応。
- **ダウンロード・検証 (`download`)**: `download_and_extract`, `download_and_extract_cancellable`, `extract_zip`, `parse_checksum`, `fetch_checksum_content`, `ProgressCallback`。
- **スワップ・再起動 (`swap`)**: `swap_in_place`, `swap_single_binary`, `swap_explicit`, `find_binary_in_extracted`, `is_dir_writable`, `check_install_dir_writable`, `spawn_new_process`, `spawn_new_process_with_args`, `restart_process`, `restart_process_with_args`。
- **クリーンアップ (`cleanup`)**: `cleanup_old_binaries`, `cleanup_old_binaries_with_log`, `cleanup_old_files_in_dir`, `cleanup_old_files_in_dir_with_retry`, `cleanup_staging_dir`, `cleanup_staging_dir_at`。
- **ログ (`log`)**: `append_log`, `append_log_with_limit`, `LogLevel`, `DEFAULT_MAX_LOG_BYTES` (256 KiB ローテーション)。
- **モック (`mock`)**: `MockReleaseBuilder`（テスト用の ZIP・SHA256SUMS・ローカルモック生成）。
- **egui タイトルバー UI (`egui_ui`, `auto_update` + `egui` feature)**: `TitlebarUpdateController`, `TitlebarUpdateAction`, `UpdateBadgeColors` により、タイトルバー上の更新通知バッジおよび確認ダイアログ描画を共通提供。

#### 2.7.4 専用エラー型 (`MoultError`)
- `Network`, `Http`, `Json`, `Io`, `Zip`, `ChecksumMismatch`, `ChecksumMissing`, `VersionParse`, `AssetNotFound`, `SwapFailed`, `AlreadyLatest`, `InvalidConfig`, `Cancelled`, `PermissionDenied` の14バリアントを提供し、`auto_update::Result<T>` としてエイリアスされています。

---

### 2.8 その他の拡張サブモジュール仕様

- **最近使ったファイル管理 (`fs::recent`, default)**: `RecentManager` により MRU 履歴の追加・重複排除・上限トリミング・お気に入りトグル・保存／読込を提供。
- **安全 ZIP 書庫閲覧・展開 (`fs::archive`, `archive` feature)**: `list_zip_entries`, `read_zip_entry_bytes`, `sanitize_archive_entry_name`, `ArchiveLimits` により、CP932 ファイル名デコード・パストラバーサル防御・展開サイズ上限ガード付きの安全な書庫操作を提供。
- **診断・クラッシュログ (`diagnostics::panic_log`, default)**: `PanicLogConfig`, `install_panic_hook`, `install_panic_hook_with_callbacks`, `record_fatal_error`, `format_utc_datetime_from_secs` により、パニック／致命的エラーの自動ログ保存と世代ローテーションを提供。
- **日本語文字種変換 (`text::ja_conv`, default)**: `convert_text`, `ConversionType` により全角/半角英数・カナ・ひらがな/カタカナ・大文字/小文字の相互変換を提供。
- **Migemo インクリメンタル検索 (`text::migemo`, `migemo` feature)**: `MigemoEngine` により内蔵辞書および SKK 辞書を用いたローマ字 ➔ 日本語正規表現ビルダー（記号エスケープ対応）を提供。
- **Windows IME 制御 (`desktop::ime`, default)**: `get_ime_open_status`, `set_ime_open_status` により自プロセスフォアグラウンドウィンドウの IME ON/OFF 状態を取得・制御（非 Windows 環境では安全なスタブを返却）。
- **ウィンドウ状態永続化 (`desktop::window_state`, `window_state` feature)**: `WindowState`, `WindowConstraints`, `RectBounds` により JSON 永続化とマルチモニタ画面外脱出防止ガードを提供。
- **Windows シェル連携 (`desktop::shell_integration`, `windows_shell` feature)**: `ShellAppConfig` によりエクスプローラ右クリックメニューおよび SendTo ショートカットの登録・解除を提供。
- **日本の祝日算出 (`calendar::jp_holidays`, `calendar` feature)**: `HolidayConfig`, `calculate_holidays`, `validate_and_parse_config`, `DEFAULT_JP_HOLIDAYS_JSON` により固定祝日・ハッピーマンデー・歴代天皇誕生日・春分/秋分・振替休日・国民の休日・特定年上書きを算出。
- **リトライ付き二重起動ガード (`desktop::acquire_single_instance_with_retry`, `windows_desktop` feature)**: 自己更新後の再起動時など、旧プロセス終了待ちの短時間リトライ付きで Named Mutex ガードを取得。


