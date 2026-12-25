//! # common_lib
//!
//! 自作アプリ群（全16ツール）で共有されるコア基盤ライブラリです。
//!
//! ## 提供モジュール
//! - [`encoding`] - 文字コード（UTF-8, UTF-8 BOM, Shift_JIS, EUC-JP）および改行コードの自動判定・安全デコード
//! - [`fs`] - `%USERPROFILE%` 等の環境変数展開、パス論理正規化、絵文字アイコン判定、最近使ったファイル (MRU) 管理、安全な ZIP 書庫展開 (`archive` feature)
//! - [`desktop`] - Named Mutex によるアプリ二重起動防止、Windows IME 制御、ウィンドウ状態永続化 (`window_state` feature)、Windows シェル連携 (`windows_shell` feature)、egui 日本語フォント自動登録・単色線画ベクターアイコン (`egui` feature)、Windows トースト通知・効果音 (`toast` feature)
//! - [`diagnostics`] - GUI / TUI / CLI 共通のパニックログ・致命的エラーログ自動保存およびローテーション
//! - [`crypto`] - 簡易データ難読化・復号
//! - [`text`] - テキスト差分計算（LCS）、日本語文字種変換 (`ja_conv`)、Migemo インクリメンタル検索 (`migemo` feature)、単語出現頻度カウント、バイト数表記、タグ自動提案
//! - [`error`] - クレート共通のエラー型および結果型
//! - [`auto_update`] - GitHub Releases 連携の脱皮型自己更新＆インプレース・スワップエンジン (`auto_update` feature)
//! - [`calendar`] - 日本の祝日算出エンジン・設定バリデーション (`calendar` feature)

#[cfg(feature = "auto_update")]
pub mod auto_update;
#[cfg(feature = "calendar")]
pub mod calendar;
pub mod crypto;
pub mod desktop;
pub mod diagnostics;
pub mod encoding;
pub mod error;
pub mod fs;
pub mod text;

// エクスポートする基本型と関数の再エクスポート
pub use crypto::{DEFAULT_SECRET_KEY, decrypt_data, encrypt_data, is_encrypted};
pub use desktop::{
    acquire_single_instance_with_retry, check_single_instance, get_ime_open_status,
    set_ime_open_status,
};
pub use diagnostics::{PanicLogConfig, install_panic_hook, record_fatal_error};
pub use encoding::{EncodingType, LineEnding, detect_encoding, detect_line_ending, to_utf8_lossy};
pub use error::{Error, Result};
pub use fs::{RecentManager, expand_env_vars, get_file_icon, normalize_path};
pub use text::{
    ConversionType, DiffPart, DiffType, compute_diff, convert_text, count_occurrences,
    format_bytes, suggest_tags,
};

/// 2つの値を加算します。
///
/// # Examples
///
/// ```
/// let result = common_lib::add(2, 2);
/// assert_eq!(result, 4);
/// ```
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
