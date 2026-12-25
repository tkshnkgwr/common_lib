# ロードマップ & Todo (TODO.md) - common_lib

[English](../en/TODO.md) | **日本語版**

本プロジェクト `common_lib` の機能実装状況、直近で対応すべきタスク、および将来的な拡張機能のアイデア（バックログ）を管理します。

---

## 1. 実装済みの機能 (Done)

### コア機能 (default)
- **文字コード・改行コード自動判定＆デコード (`encoding`)**:
  - UTF-8, UTF-8 BOM, Shift_JIS, EUC-JP の自動判別 (`detect_encoding`)。
  - CRLF, LF, CR, Mixed, None の改行コード自動判別 (`detect_line_ending`)。
  - 不正バイトやShift_JIS/EUC-JPを安全にUTF-8文字列に変換するlossyデコーダ (`to_utf8_lossy`)。
- **ファイルシステム・パス・履歴・ZIP書庫 (`fs`)**:
  - `%USERPROFILE%`, `$HOME`, `~` などの環境変数安全展開 (`fs::path::expand_env_vars`)。
  - `.` や `..`、不要な区切り文字を解決する純粋論理パス正規化 (`fs::path::normalize_path`)。
  - 拡張子・ファイル名・ディレクトリ名に応じた絵文字アイコン軽量マッピング (`fs::icon::get_file_icon`, `get_dir_icon`, `get_icon`)。
  - 最近使ったファイル (MRU)・お気に入り履歴管理 (`fs::recent::RecentManager`)。
  - CP932 対応・Zip Slip / Zip Bomb 対策付き安全 ZIP 書庫一覧取得・展開 (`fs::archive`, `archive` feature)。
- **クラッシュ・診断ログ (`diagnostics`)**:
  - GUI / TUI / CLI 共通のパニックフック・致命的エラーログ自動保存＆ローテーション (`diagnostics::panic_log`)。
- **データ暗号化・復号 (`crypto`)**:
  - XOR + Base64による外部依存なしの軽量データ暗号化・復号 (`encrypt_data`, `decrypt_data`, `is_encrypted`)。
- **二重起動防止機能 (Named Mutex チェック & RAIIガード)**:
  - Windows API (`CreateMutexW`) による多重起動防止の仕組み (`check_single_instance`)。
  - アプリ生存期間を通じてロックを安全に維持し、終了時に自動解放する `SingleInstanceGuard` および `acquire_single_instance`。
  - 非Windows環境におけるダミー構造体およびダミースタブの提供。
- **テキスト差分・文字種変換・Migemo検索 (`text`)**:
  - 動的計画法（LCS: 最長共通部分列）を利用した、行単位のテキスト比較・差分検出エンジン (`compute_diff`)。
  - 大文字小文字を区別しない単語出現回数カウント (`count_occurrences`)。
  - バイト数データを人間が読みやすい形式 (`B`, `K`, `M`, `G`) に変換する機能 (`format_bytes`)。
  - タイトル、本文、説明の重要度スコア（タイトル出現は重み2倍）を計算するタグ提案アルゴリズム (`suggest_tags`)。
  - 全角/半角・ひらがな/カタカナ・大文字/小文字変換 (`text::ja_conv::convert_text`, `ConversionType`)。
  - 内蔵辞書・SKK 辞書対応のローマ字日本語インクリメンタル検索 (`text::migemo::MigemoEngine`, `migemo` feature)。

### GUI・デスクトップ・自己更新機能 (オプトイン含む)
- **Windows IME 制御 (`desktop::ime`)**:
  - 自プロセスフォアグラウンドウィンドウに対する IME ON/OFF 状態取得・切替 (`get_ime_open_status`, `set_ime_open_status`)。
- **ウィンドウ状態永続化＆画面外脱出防止 (`desktop::window_state`, `window_state` feature)**:
  - JSON による位置・サイズ保存とマルチモニタ環境での安全ガード (`WindowState`, `WindowConstraints`)。
- **Windows シェル連携 (`desktop::shell_integration`, `windows_shell` feature)**:
  - エクスプローラ右クリックメニューおよび SendTo ショートカットの登録・解除 (`ShellAppConfig`)。
- **egui 日本語フォント自動セットアップ (`desktop::font`, `egui` feature)**:
  - Windows（メイリオ、游ゴシック、MSゴシック等）、macOS（ヒラギノ等）、Linux（Noto Sans CJK等）のシステムフォントを自動探索し、`egui 0.38`（`Arc<FontData>`）へフォールバック含めて登録。豆腐（□）文字化けを完全防止。
- **egui 単色線画ベクターアイコン (`desktop::ui_icons`, `egui` feature)**:
  - 外部画像・SVG 依存なしで `egui::Painter` 基本図形のみで描画する全 85 種の単色アウトラインアイコン (`UiIcon`) と、見出し・ボタン・選択可能トグル部品 (`ui_icon`, `ui_icon_heading`, `ui_icon_button`, `ui_icon_button_colored`, `ui_icon_selectable`) を提供。
- **Windows トースト通知 ＆ 効果音 (`desktop::toast`, `toast` feature)**:
  - `notify-rust` による Windows ネイティブのデスクトップトースト通知表示 (`show_toast`)。
  - Win32 API `MessageBeep` を利用した情報音・警告音・エラー音等のシステム効果音再生 (`play_system_sound`)。
- **脱皮型自己更新＆インプレース・スワップエンジン (`auto_update`, `auto_update` feature)**:
  - GitHub Releases API 照会（TTL キャッシュ・ETag・リトライ・プレリリース／スキップバージョン対応）、ストリーミングダウンロード（進捗コールバック・キャンセル対応）、SHA-256 検証＆ZIP展開、実行中バイナリの `.old` リネーム置換とペアバイナリ同期、起動時の自動クリーンアップ、ローテーション付きログ出力、`egui_ui` タイトルバー更新バッジ／ダイアログ（`auto_update` + `egui`）、およびモックテスト基盤（`MockReleaseBuilder`）を統合。
- **日本の祝日算出エンジン (`calendar::jp_holidays`, `calendar` feature)**:
  - 内蔵標準 JSON および外部設定に基づき、固定祝日・ハッピーマンデー・歴代天皇誕生日・春分/秋分・振替休日・国民の休日・特例上書きを型安全に算出。

### 開発・品質管理基盤
- **フィーチャーフラグによる依存分離**:
  - CLI向け軽量コア構成 (`default`) と、オプトイン構成 (`windows_desktop`, `egui`, `toast`, `window_state`, `windows_shell`, `archive`, `migemo`, `calendar`, `auto_update`, `full`) の完全分離。
- **テスト・ベンチマーク自動化**:
  - ユニットテスト（全80件）および Doctest（全27件）の完全合格（計107件）。
  - `criterion` を用いた LCS 差分計算 (`benches/text_diff.rs`) および文字コード自動判定 (`benches/encoding.rs`) のパフォーマンスベンチマークを整備。
- **CI/CD環境**:
  - GitHub Actions によるビルド・テスト・Clippy・Rustfmtの自動チェックワークフローの構築。
- **ドキュメンテーションと多言語化**:
  - `docs/ja/` および `docs/en/` 構造による完全多言語ドキュメント体系の維持・更新。

---

## 2. 直近のタスク (Todo)

### [Todo]
- **非Windows環境向けCIテストの拡充**:
  - GitHub Actions において Linux / macOS ランナーでのテストを実行し、クロスプラットフォーム動作の継続的検証。

---

## 3. 将来の拡張提案 (Backlog)

- **他OS環境における二重起動防止機能の実装**:
  - 現状ダミー実装になっている Linux / macOS 環境向けに、ファイルロック（`flock`）や UNIX ドメインソケットを用いたクロスプラットフォーム二重起動防止の実装。
- **ストリーミング/大容量ファイルの文字コード判定・変換**:
  - `std::io::Read` ストリームからの先頭バッファ読み取りによる、メモリ一括読み込みを行わない巨大ファイル向け文字コード検出。
- **トースト通知のインタラクティブアクション対応 (`desktop::toast`)**:
  - ボタン付き通知やクリック時のコールバック受信などのインタラクティブ通知サポート。
- **テストカバレッジの可視化**:
  - Codecov などのツールを CI ワークフローに組み込み、テストカバレッジの自動計測とバッジ表示。
- **簡易形態素解析によるタグ自動提案の高度化**:
  - `suggest_tags` について、日本語などの自然言語に配慮した簡易的な単語境界分割処理や、TF-IDF のような重み付けロジックの導入。

