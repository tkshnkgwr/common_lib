# common_lib

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Rust: 2024](https://img.shields.io/badge/Rust-2024-orange.svg)](https://www.rust-lang.org/)
![Platform: Windows | Cross-platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Cross--platform-blue.svg)
[![GitHub release](https://img.shields.io/github/v/release/tkshnkgwr/common_lib.svg)](https://github.com/tkshnkgwr/common_lib/releases)
[![CI Status](https://github.com/tkshnkgwr/common_lib/actions/workflows/ci.yml/badge.svg)](https://github.com/tkshnkgwr/common_lib/actions/workflows/ci.yml)

[English](README.md) | **日本語版**

`common_lib` は、自作アプリ群（全16ツール）で共有されるRust製コア基盤ライブラリです。クロスプラットフォームで動作する基本機能（文字コード・改行自動判定、テキスト差分、環境変数展開・パス正規化、暗号化、アイコン判定）と、オプトインで利用可能な拡張機能（egui 日本語フォント設定、Windows トースト通知・効果音、二重起動防止、GitHub Releases 連携の脱皮型自己更新）を提供します。

## 📦 主なモジュール構成

| モジュール                   | 有効化フィーチャー           | 主な機能・提供API                                                                |
| :--------------------------- | :--------------------------- | :------------------------------------------------------------------------------- |
| `encoding`                   | **default**                  | 文字コード自動判定 (`detect_encoding`), 改行検出, UTF-8安全デコード              |
| `fs::path`                   | **default**                  | 環境変数安全展開 (`expand_env_vars`), パス論理正規化 (`normalize_path`)          |
| `fs::icon`                   | **default**                  | 拡張子・ファイル名絵文字アイコンマッピング (`get_file_icon`, `get_icon`)         |
| `fs::recent`                 | **default**                  | 最近使ったファイル (MRU)・お気に入り履歴管理 (`RecentManager`)                   |
| `fs::archive`                | `archive` (オプトイン)       | CP932対応・ZIPボム対策付き安全ZIP一覧取得＆展開 (`list_zip_entries`)             |
| `diagnostics::panic_log`     | **default**                  | パニック・致命的エラーログ自動保存＆ローテーション (`install_panic_hook`)        |
| `crypto`                     | **default**                  | 簡易データ暗号化・復号 (`encrypt_data`, `decrypt_data`)                          |
| `text`                       | **default**                  | テキスト差分計算 (`compute_diff`), バイト数フォーマット (`format_bytes`)         |
| `text::ja_conv`              | **default**                  | 全角/半角・かな/カナ・大文字/小文字変換 (`convert_text`, `ConversionType`)       |
| `text::migemo`               | `migemo` (オプトイン)        | ローマ字日本語検索正規表現ビルダー (`MigemoEngine`)                              |
| `desktop`                    | **default**                  | Named Mutex によるアプリ二重起動防止 (`check_single_instance`)                   |
| `desktop::ime`               | **default**                  | Windows IME ON/OFF 状態取得・制御 (`get_ime_open_status`, `set_ime_open_status`) |
| `desktop::window_state`      | `window_state` (オプトイン)  | ウィンドウ位置・サイズ永続化＆画面外脱出防止ガード (`WindowState`)               |
| `desktop::shell_integration` | `windows_shell` (オプトイン) | Windows 右クリックメニュー＆SendTo 登録・解除 (`ShellAppConfig`)                 |
| `desktop::font`              | `egui` (オプトイン)          | システム日本語フォント自動探索＆豆腐化防止 (`setup_japanese_fonts`)              |
| `desktop::ui_icons`          | `egui` (オプトイン)          | 単色線画ベクターアイコン85種＆UI部品 ([カタログ](docs/ja/UI_ICONS.md))           |
| `desktop::toast`             | `toast` (オプトイン)         | Windows トースト通知 (`show_toast`), システム効果音 (`play_system_sound`)        |
| `auto_update`                | `auto_update` (オプトイン)   | GitHub Releases 照会・SHA-256検証・自己更新スワップ (`UpdateManager`)            |
| `auto_update::egui_ui`       | `auto_update` + `egui`       | egui タイトルバー向け更新バッジ＆確認ダイアログ制御 (`TitlebarUpdateController`) |
| `calendar::jp_holidays`      | `calendar` (オプトイン)      | 日本の祝日算出エンジン・JSON設定バリデーション (`calculate_holidays`)            |

## 🚀 利用方法

`Cargo.toml` に依存関係を追加します：

```toml
[dependencies]
# 基本機能のみ（CLIツール向け軽量構成）
common_lib = { path = "../common_lib" }

# egui アプリ向け（日本語フォント設定・単色線画アイコンを有効化）
# common_lib = { path = "../common_lib", features = ["egui"] }

# トースト通知機能を利用する場合
# common_lib = { path = "../common_lib", features = ["toast"] }

# ウィンドウ状態永続化＆画面外脱出防止ガードを利用する場合
# common_lib = { path = "../common_lib", features = ["window_state"] }

# Windows 右クリックメニュー＆SendTo 連携を利用する場合
# common_lib = { path = "../common_lib", features = ["windows_shell"] }

# 安全な ZIP 書庫一覧取得・展開を利用する場合
# common_lib = { path = "../common_lib", features = ["archive"] }

# 日本語 Migemo インクリメンタル検索を利用する場合
# common_lib = { path = "../common_lib", features = ["migemo"] }

# 日本の祝日算出エンジンを利用する場合
# common_lib = { path = "../common_lib", features = ["calendar"] }

# GitHub Releases 連携の自己更新機能を利用する場合
# common_lib = { path = "../common_lib", features = ["auto_update"] }

# すべてのオプトイン機能を一括有効化する場合
# common_lib = { path = "../common_lib", features = ["full"] }
```

### コード例

```rust
use common_lib::encoding::{detect_encoding, to_utf8_lossy};
use common_lib::fs::{expand_env_vars, get_file_icon, normalize_path};
use std::path::Path;

// 1. 文字コード自動判定 & デコード
let bytes = b"Hello, World!";
let enc = detect_encoding(bytes);
let text = to_utf8_lossy(bytes);

// 2. 環境変数展開 & パス正規化
let path = expand_env_vars(r"%USERPROFILE%\Documents\..\Desktop");
let normalized = normalize_path(&path);

// 3. ファイルアイコン取得
let icon = get_file_icon(Path::new("src/main.rs")); // "🦀"
let toml_icon = get_file_icon(Path::new("Cargo.toml")); // "📦"
```

## 📄 ライセンス

本プロジェクトは GNU General Public License v3.0 or later (GPL-3.0-or-later) のもとで公開されています - Copyright (c) 2026 tkshnkgwr。詳細は [LICENSE](LICENSE) をご覧ください。
