# 変更履歴 (CHANGELOG.md) - common_lib

[English](../en/CHANGELOG.md) | **日本語版**

本プロジェクトの変更履歴です。

## [0.7.0] - 2026-12-25

### Added
- **egui 単色線画ベクターアイコン (`desktop::ui_icons`, `egui` feature)**:
  - 外部画像・SVG 依存なしで `egui::Painter` 基本図形のみで描画する全 85 種の単色アウトラインアイコン (`UiIcon`) を追加。
  - アイコン描画・UI 部品関数（`paint_ui_icon`, `ui_icon`, `ui_icon_heading`, `ui_icon_button`, `ui_icon_button_colored`, `ui_icon_selectable`）を提供。
  - 全 85 種のカタログ（`docs/{ja,en}/UI_ICONS.md`）および自動生成ベクターギャラリー画像（`docs/assets/ui_icons_gallery.svg`）を追加。

---

## [0.6.0] - 2026-12-16

### Added
- **日本の祝日算出エンジン (`calendar::jp_holidays`, `calendar` feature)**: 内蔵標準 JSON および外部設定対応の祝日算出・バリデーション機能を追加。
- **egui タイトルバー向け更新 UI (`auto_update::egui_ui`, `auto_update` + `egui` feature)**: 更新バッジおよび確認ダイアログの共通コントローラを追加。
- **リトライ付き二重起動ガード (`desktop::acquire_single_instance_with_retry`)**: 自己更新後の再起動時などに対応した短時間リトライ付き Named Mutex 取得を追加。

### Fixed
- `calendar::jp_holidays` の `day_of_week` / `get_nth_monday` 境界値アンダーフローガード、および `auto_update`（`swap.rs` / `check.rs`）のパス要素サニタイズ・検証を追加。
- `text::suggest_tags` の同スコア時の並び順をタグ名タイブレークで決定論化。
- `.github/workflows/release.yml` の冗長なサブディレクトリチェックアウトをルートチェックアウトへ簡素化。

---

## [0.5.1] - 2026-12-16

### Changed
- `.github/workflows/release.yml` をドラフト作成（`draft: true`）から自動公開（`draft: false`）へ変更し、リリースタイトルおよび変更履歴リンクを付与。

---

## [0.5.0] - 2026-12-16

### Added
- **脱皮型自己更新＆インプレース・スワップモジュール (`auto_update`, `auto_update` feature)**:
  - GitHub Releases API 照会（ETag / TTL キャッシュ、リトライ、プレリリース・スキップバージョン対応）。
  - ストリーミングダウンロード（進捗コールバック・キャンセル対応）、既定必須の SHA-256 チェックサム検証、および ZIP 展開。
  - Windows の実行中ファイルロックを回避する `.old` インプレース・リネーム＆スワップ、ペアバイナリ同期、再起動ユーティリティ。
  - 起動時の `*.old` および一時ステージングディレクトリ自動クリーンアップ、サイズローテーション付きログ出力、`MockReleaseBuilder` テスト基盤。
  - オプトイン依存（`ureq`, `zip`, `sha2`, `semver`, `serde_json`, `thiserror`）を `auto_update` および `full` feature に統合。
- **新規共通ユーティリティモジュール群**:
  - `fs::recent`（MRU・お気に入り履歴管理 `RecentManager`）、`fs::archive`（CP932・ZIPボム対策付き安全 ZIP 展開、`archive` feature）。
  - `diagnostics::panic_log`（GUI/TUI/CLI 共通パニック・致命的エラーログ自動保存＆ローテーション）。
  - `text::ja_conv`（全角/半角・かな/カナ・大文字/小文字変換）、`text::migemo`（内蔵辞書＋SKK辞書対応のローマ字日本語インクリメンタル検索、`migemo` feature）。
  - `desktop::ime`（Windows IME ON/OFF 状態取得・制御）、`desktop::window_state`（ウィンドウ位置・サイズ永続化＆画面外脱出防止ガード、`window_state` feature）、`desktop::shell_integration`（Windows 右クリックメニュー＆SendTo 登録・解除、`windows_shell` feature）。
  - `Error::Serialization(String)` バリアントを追加。
- **パフォーマンスベンチマーク ＆ 品質基盤**:
  - `criterion` を用いたベンチマークテスト（`benches/text_diff.rs`, `benches/encoding.rs`）を追加。
  - `.gitattributes` を配置して改行コードを LF 統一し、`.github/workflows/ci.yml`・`release.yml` を `--all-features` / `cargo doc` 検証対応へ強化。

### Changed
- `egui` オプショナル依存を `0.29` から `0.38` へ更新（`FontDefinitions` の `Arc<FontData>` 対応）。
- `compute_diff` のバックトラック結果構築を `insert(0)` から `push` + `reverse` へ最適化、`format_bytes` を `f64` 精度化。

### Fixed
- `crypto::encrypt_data` / `decrypt_data` で空キー入力時にインデックス範囲外パニックが発生する不具合を修正。
- `auto_update::log::format_utc_timestamp` の UTC 日付変換定数誤り（境界日アンダーフロー）を修正。
- `auto_update::download` およびステージングディレクトリ名に対するパストラバーサル検証、SHA-256 チェックサムの 64 桁 16 進検証、スワップ失敗時のロールバック安全性、および `apply()` 失敗時の `Failed` 状態遷移を修正。
- `text::count_occurrences` で検索語の大文字が小文字化されない不具合、および `text::migemo` の記号入力時正規表現エスケープ漏れを修正。
- `desktop::ime::set_ime_open_status` の非 Windows スタブ戻り値を RustDoc 仕様（`false`）と一致させ、`diagnostics::panic_log` のユーザーコールバックを `catch_unwind` で保護。

### Removed
- ルート直下の旧 `CHANGELOG.md` を削除し、`docs/ja/CHANGELOG.md` および `docs/en/CHANGELOG.md` へ一本化。

---

## [0.4.0] - 2026-10-27

### Changed
- **ライセンスの変更**:
  - ライセンスを MIT License から GNU General Public License v3.0 or later (GPL-3.0-or-later) へ移行。
  - `Cargo.toml`、`LICENSE`、および各種ドキュメント（`README.md`、`README_JA.md`）のライセンス表記とバッジを更新。

---

## [0.3.0] - 2026-10-09

### Added
- **文字コード・改行コード自動判定＆安全デコードモジュール (`encoding`)**:
  - `detect_encoding`: UTF-8, UTF-8 BOM, Shift_JIS, EUC-JP の自動判別。
  - `detect_line_ending`: CRLF, LF, CR, Mixed, None の改行形式自動判別。
  - `to_utf8_lossy`: 不正バイトやShift_JIS/EUC-JPを安全にUTF-8文字列へlossy変換。
- **ファイルシステム・パスモジュール (`fs`)**:
  - `fs::path::expand_env_vars`: `%USERPROFILE%`, `$HOME`, `~` などの環境変数安全展開。
  - `fs::path::normalize_path`: ディスクアクセス不要の純粋論理パス正規化（`.`, `..` の解決）。
  - `fs::icon::get_file_icon`, `get_dir_icon`, `get_icon`: ファイル名・拡張子・フォルダ名に応じた絵文字アイコン軽量マッピング。
- **データ暗号化・復号モジュール (`crypto`)**:
  - `encrypt_data`, `decrypt_data`, `is_encrypted`: XOR + Base64による軽量な暗号化・復号。
- **デスクトップ拡張モジュール (`desktop`)**:
  - `desktop::font::setup_japanese_fonts`: `egui` 向けシステム日本語フォント自動探索＆豆腐化防止セットアップ (`egui` feature)。
  - `desktop::toast::show_toast`: Windows ネイティブのトースト通知表示 (`toast` feature)。
  - `desktop::toast::play_system_sound`: Win32 API `MessageBeep` によるシステム効果音再生。
- **フィーチャーフラグによるオプトイン依存分離**:
  - CLI向け軽量コア構成 (`default`) と GUI/通知向け構成 (`egui`, `toast`, `full`) の分離。
- **エラー型の拡張 (`error`)**:
  - `Error::Toast`, `Error::Io` のバリアント追加、および `From<std::io::Error>` 実装。

---

## [0.2.0] - 2026-07-22

### Added
- ドキュメント構造の多言語化対応 (`docs/ja/`, `docs/en/`)。
- テスト方針・実行ガイド (`docs/ja/TESTING.md`, `docs/en/TESTING.md`) およびリリース手順書 (`docs/ja/RELEASE.md`, `docs/en/RELEASE.md`) の追加。
- AIエージェント指示書 (`AGENTS.md`) の更新。

---

## [0.1.0] - 2026-03-31

### Added
- ライブラリの初版リリース。
- Windows環境における二重起動防止機能 (`check_single_instance` および `desktop::acquire_single_instance`)。
- LCS（最長共通部分列）によるテキスト行単位の差分計算機能 (`compute_diff`)。
- 単語出現回数カウント (`count_occurrences`)、バイト数フォーマット (`format_bytes`)、タグ自動提案機能 (`suggest_tags`) の実装。
- ドキュメントおよびCI/CDパイプラインの初期構築。
