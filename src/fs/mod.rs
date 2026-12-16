//! # fs
//!
//! ファイルシステムおよびパス操作に関する共通ユーティリティを提供します。
//! - `archive`: CP932 対応・ZIP ボム対策付き安全 ZIP 書庫一覧取得および展開（`archive` feature）
//! - `icon`: ファイル名・拡張子・フォルダ名に応じた絵文字アイコン判定
//! - `path`: `%USERPROFILE%` 等の環境変数展開およびパスの論理正規化
//! - `recent`: 最近使ったファイル (MRU) およびお気に入りファイルの履歴管理・永続化

#[cfg(feature = "archive")]
pub mod archive;
pub mod icon;
pub mod path;
pub mod recent;

#[cfg(feature = "archive")]
pub use archive::{
    ArchiveEntry, ArchiveLimits, DEFAULT_MAX_ARCHIVE_ENTRIES, DEFAULT_MAX_ARCHIVE_ENTRY_BYTES,
    decode_zip_entry_name, is_zip_path_and_magic, list_zip_entries, list_zip_entries_with_limits,
    read_zip_entry_bytes, read_zip_entry_bytes_with_limits, sanitize_archive_entry_name,
};
pub use icon::{get_dir_icon, get_file_icon, get_icon};
pub use path::{expand_env_vars, normalize_path};
pub use recent::{DEFAULT_MAX_RECENT, RecentManager};
