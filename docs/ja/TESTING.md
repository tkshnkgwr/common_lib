# テスト方針・実行ガイド (TESTING.md) - common_lib

[English](../en/TESTING.md) | **日本語版**

本文書は、`common_lib` プロジェクトにおけるユニットテスト、品質検証、およびテスト観点に関する方針と実行手順をまとめたドキュメントです。

---

## 1. テスト概要

`common_lib` は各種アプリに組み込まれる共通ライブラリであり、高い信頼性と堅牢性を維持するために包括的なユニットテストおよび自動検証を実施します。

主要なテスト観点：

- **文字コード・改行判定 (`encoding`)**: UTF-8/BOM/Shift_JIS/EUC-JP の自動判別、各種改行形式 (CRLF, LF, CR, Mixed, None) の検出、不正バイト列での安全なlossyデコード
- **パス操作・アイコン・履歴・ZIP書庫 (`fs`)**: `%USERPROFILE%`, `$HOME`, `~` の環境変数展開、論理パス正規化、絵文字アイコンマッピング、`RecentManager` の追加・お気に入り・永続化、`fs::archive` の CP932 デコード・パストラバーサル防御・ラウンドトリップ展開 (`archive` feature)
- **診断・パニックログ (`diagnostics`)**: UTC 時刻変換、構造化レポート生成、致命的エラー保存、ログローテーション
- **二重起動防止・IME・デスクトップ拡張 (`desktop`)**: Named Mutex 重複検出・RAII ガード、IME 制御の非パニック確認、`WindowState` の JSON 永続化・画面外安全ガード (`window_state` feature)、`ShellAppConfig` 構築検証 (`windows_shell` feature)、egui 日本語フォント登録 (`egui` feature)、トースト通知＆効果音 (`toast` feature)
- **データ難読化 (`crypto`)**: 暗号化・復号ラウンドトリップ、空文字・空キー耐性、不正キー検出
- **テキスト差分・文字種変換・Migemo (`text`)**: LCS 差分計算、大文字小文字非区別カウント、バイト表記、タグ提案、`ja_conv` の全角/半角・かな変換、`MigemoEngine` のローマ字／促音／SKK辞書／記号エスケープ検証 (`migemo` feature)
- **自動アップデート (`auto_update`, `auto_update` feature)**: パストラバーサル検証、SHA-256 チェックサム64桁16進検証、UTC タイムスタンプ境界日検証、`egui_ui` 進捗・エラーメッセージ整形（`auto_update` + `egui`）、および `MockReleaseBuilder` を用いたローカル結合テスト基盤
- **日本の祝日算出 (`calendar`, `calendar` feature)**: 固定祝日・ハッピーマンデー移行・歴代天皇誕生日・春分/秋分・振替休日・国民の休日・1948年境界・2020/2021年特例上書き・設定 JSON バリデーションエラー検証

---

## 2. テストの実行手順

ローカル環境でのテスト実行手順は以下の通りです。

### ユニットテストの実行（デフォルト構成）

```bash
cargo test
```

### 全機能（オプトイン含む）でのテスト実行

```bash
cargo test --all-features
```

### 特定のモジュール・テストケースのみ実行

```bash
cargo test encoding::tests
cargo test test_normalize_path
```

### ベンチマークテストの実行 (`criterion`)

LCS 差分計算（`benches/text_diff.rs`）および文字コード自動判定（`benches/encoding.rs`）のパフォーマンス計測を実行できます。HTML レポートは `target/criterion/report/index.html` に生成されます。

```bash
# 全ベンチマークを実行
cargo bench --bench text_diff --bench encoding

# 個別に実行
cargo bench --bench text_diff
cargo bench --bench encoding
```

### 品質・コード検証コマンド

コード変更完了時には、以下の標準コマンドが全てエラー・警告なしで合格することを確認します：

```bash
# 1. 全機能でのユニットテスト・Doctest実行
cargo test --all-features

# 2. 静的解析 (Clippy)
cargo clippy --all-features -- -D warnings

# 3. コードフォーマット検証
cargo fmt --check

# 4. Rustdoc ビルド検証
cargo doc --all-features --no-deps
```

---

## 3. テストの記述ガイドライン

1. **モジュール内テスト**:
   - 各ソースファイル（`text.rs`, `desktop.rs`, `lib.rs` 等）の末尾に `#[cfg(test)] mod tests` を配置し、非公開関数や内部ロジックをテストします。
2. **パニック回避のテスト**:
   - 不正な入力（空文字列、巨大数値等）に対してもパニックせず適切な結果または `Err` を返すことをテストします。
3. **OS依存テストの条件分岐**:
   - Windows固有処理や他OS固有処理には `#[cfg(target_os = "windows")]` や `#[cfg(not(target_os = "windows"))]` 属性を付与します。
