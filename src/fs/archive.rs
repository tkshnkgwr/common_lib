//! 圧縮ファイル（ZIP アーカイブ）のエントリ一覧取得・安全展開モジュール。
//!
//! 拡張子とマジックバイトによる ZIP 検知、Shift_JIS (CP932) 日本語ファイル名の
//! フォールバックデコード、ZIP ボム対策（エントリ数・展開サイズ上限）、
//! パストラバーサル無害化を備えた読み取り専用アーカイブ閲覧基盤を提供します。

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// 1 アーカイブあたり読み取る既定の最大エントリ数（異常巨大 ZIP ガード）。
pub const DEFAULT_MAX_ARCHIVE_ENTRIES: usize = 10_000;

/// 1 エントリあたりメモリ展開を許可する既定の最大サイズ（50 MiB、ZIP ボム対策）。
pub const DEFAULT_MAX_ARCHIVE_ENTRY_BYTES: u64 = 50 * 1024 * 1024;

/// ZIP 閲覧・展開時の安全ガード上限設定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveLimits {
    /// 読み取りを許可する最大エントリ数
    pub max_entries: usize,
    /// 1 エントリあたりの最大展開サイズ（バイト）
    pub max_entry_bytes: u64,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        Self {
            max_entries: DEFAULT_MAX_ARCHIVE_ENTRIES,
            max_entry_bytes: DEFAULT_MAX_ARCHIVE_ENTRY_BYTES,
        }
    }
}

/// ZIP アーカイブ内の 1 エントリ情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    /// アーカイブ内のインデックス（`ZipArchive::by_index` 用）
    pub index: usize,
    /// 表示・参照用の正規化済み相対パス（`/` 区切り、パストラバーサル除去済み）
    pub name: String,
    /// 圧縮サイズ（バイト）
    pub compressed_size: u64,
    /// 展開後サイズ（バイト）
    pub uncompressed_size: u64,
    /// ディレクトリエントリかどうか
    pub is_dir: bool,
    /// 更新日時（`YYYY-MM-DD HH:MM` 形式、不明時は `-`）
    pub modified: String,
}

/// 指定パスが `.zip` 拡張子かつ ZIP マジックバイトを持つかどうかを判定します。
pub fn is_zip_path_and_magic(path: &Path) -> bool {
    let is_zip_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !is_zip_ext || !path.is_file() {
        return false;
    }

    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 4];
    if file.read_exact(&mut magic).is_err() {
        return false;
    }
    matches!(
        magic,
        [0x50, 0x4B, 0x03, 0x04] | [0x50, 0x4B, 0x05, 0x06] | [0x50, 0x4B, 0x07, 0x08]
    )
}

/// ZIP エントリの生ファイル名バイト列をデコードします（UTF-8 優先、失敗時は Shift_JIS / CP932）。
pub fn decode_zip_entry_name(raw_bytes: &[u8]) -> String {
    let decoded = if let Ok(s) = std::str::from_utf8(raw_bytes) {
        s.to_string()
    } else {
        let (cow, _, _) = encoding_rs::SHIFT_JIS.decode(raw_bytes);
        cow.into_owned()
    };
    sanitize_archive_entry_name(&decoded)
}

/// パストラバーサル（`..` や先頭 `/`・`\`・ドライブレター）を除去し、`/` 区切りの安全な相対パスへ正規化します。
///
/// # Examples
///
/// ```
/// use common_lib::fs::archive::sanitize_archive_entry_name;
///
/// assert_eq!(sanitize_archive_entry_name(r"..\..\etc\passwd"), "etc/passwd");
/// assert_eq!(sanitize_archive_entry_name(r"C:\dir\sub\file.txt"), "dir/sub/file.txt");
/// ```
pub fn sanitize_archive_entry_name(raw: &str) -> String {
    let normalized = raw.replace('\\', "/");
    let has_trailing_slash = normalized.ends_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." || seg.contains(':') {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    let mut out = parts.join("/");
    if has_trailing_slash && !out.is_empty() {
        out.push('/');
    }
    out
}

/// 既定の安全上限（[`ArchiveLimits::default`]）を用いて ZIP アーカイブ内のエントリ一覧を取得します。
///
/// # Errors
/// ファイルを開けない、不正な ZIP 形式、またはエントリ数が上限を超える場合にエラーメッセージを返します。
pub fn list_zip_entries(archive_path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    list_zip_entries_with_limits(archive_path, &ArchiveLimits::default())
}

/// 指定した安全上限を用いて ZIP アーカイブ内のエントリ一覧を取得します（ヘッダのみ走査するため高速）。
///
/// # Errors
/// ファイルを開けない、不正な ZIP 形式、またはエントリ数が `limits.max_entries` を超える場合にエラーメッセージを返します。
pub fn list_zip_entries_with_limits(
    archive_path: &Path,
    limits: &ArchiveLimits,
) -> Result<Vec<ArchiveEntry>, String> {
    let file = File::open(archive_path).map_err(|e| format!("ZIP ファイルを開けません: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("ZIP アーカイブの解析に失敗しました: {e}"))?;

    let total = archive.len();
    if total > limits.max_entries {
        return Err(format!(
            "エントリ数が上限 ({} 件) を超えています ({total} 件)",
            limits.max_entries
        ));
    }

    let mut entries = Vec::with_capacity(total);
    for idx in 0..total {
        let entry = archive
            .by_index_raw(idx)
            .map_err(|e| format!("ZIP エントリ #{idx} の読み取りに失敗しました: {e}"))?;
        let name = decode_zip_entry_name(entry.name_raw());
        if name.is_empty() {
            continue;
        }
        let is_dir = entry.is_dir() || name.ends_with('/');
        let modified = entry
            .last_modified()
            .map(|dt| {
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute()
                )
            })
            .unwrap_or_else(|| "-".to_string());

        entries.push(ArchiveEntry {
            index: idx,
            name,
            compressed_size: entry.compressed_size(),
            uncompressed_size: entry.size(),
            is_dir,
            modified,
        });
    }

    entries.sort_by_key(|a| a.name.to_lowercase());
    Ok(entries)
}

/// 既定の安全上限を用いて ZIP アーカイブ内の指定インデックスのエントリを安全にメモリ展開します。
///
/// # Errors
/// サイズ上限超過（ZIP ボム対策）、パスワード保護（暗号化）、展開エラー時にエラーメッセージを返します。
pub fn read_zip_entry_bytes(archive_path: &Path, entry_index: usize) -> Result<Vec<u8>, String> {
    read_zip_entry_bytes_with_limits(archive_path, entry_index, &ArchiveLimits::default())
}

/// 指定した安全上限を用いて ZIP アーカイブ内の指定インデックスのエントリを安全にメモリ展開します。
///
/// # Errors
/// サイズ上限超過、ディレクトリ指定、パスワード保護、展開エラー時にエラーメッセージを返します。
pub fn read_zip_entry_bytes_with_limits(
    archive_path: &Path,
    entry_index: usize,
    limits: &ArchiveLimits,
) -> Result<Vec<u8>, String> {
    let file = File::open(archive_path).map_err(|e| format!("ZIP ファイルを開けません: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("ZIP アーカイブの解析に失敗しました: {e}"))?;

    let mut entry = archive.by_index(entry_index).map_err(|e| match e {
        zip::result::ZipError::UnsupportedArchive(msg) if msg.contains("Password") => {
            "パスワード保護（暗号化）された ZIP エントリは現在閲覧できません".to_string()
        }
        other => format!("ZIP エントリの展開に失敗しました: {other}"),
    })?;

    if entry.is_dir() {
        return Err("ディレクトリエントリはファイルとして開けません".to_string());
    }
    if entry.size() > limits.max_entry_bytes {
        let mb = entry.size() as f64 / (1024.0 * 1024.0);
        return Err(format!("展開後サイズが上限を超えています ({mb:.1} MB)"));
    }

    let cap = usize::try_from(entry.size())
        .unwrap_or(1024 * 1024)
        .min(1024 * 1024);
    let mut buf = Vec::with_capacity(cap);
    let mut limited = (&mut entry).take(limits.max_entry_bytes.saturating_add(1));
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("ZIP エントリの読み込みに失敗しました: {e}"))?;

    if buf.len() as u64 > limits.max_entry_bytes {
        return Err("展開データが上限サイズを超過したため中断しました".to_string());
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn test_sanitize_archive_entry_name() {
        assert_eq!(
            sanitize_archive_entry_name("../../secret.txt"),
            "secret.txt"
        );
        assert_eq!(
            sanitize_archive_entry_name(r"C:\foo\bar\..\baz.rs"),
            "foo/baz.rs"
        );
        assert_eq!(sanitize_archive_entry_name("dir/sub/"), "dir/sub/");
    }

    #[test]
    fn test_decode_zip_entry_name_shift_jis() {
        let (sjis_bytes, _, _) = encoding_rs::SHIFT_JIS.encode("テスト/日本語.txt");
        assert_eq!(decode_zip_entry_name(&sjis_bytes), "テスト/日本語.txt");
    }

    #[test]
    fn test_list_and_read_zip_roundtrip() {
        let temp = tempfile::tempdir().expect("tempdir 作成成功");
        let zip_path = temp.path().join("sample.zip");

        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = SimpleFileOptions::default();
            writer.start_file("hello.txt", options).unwrap();
            writer.write_all(b"Hello, common_lib!").unwrap();
            writer.finish().unwrap();
        }

        assert!(is_zip_path_and_magic(&zip_path));
        let entries = list_zip_entries(&zip_path).expect("一覧取得成功");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "hello.txt");

        let bytes = read_zip_entry_bytes(&zip_path, entries[0].index).expect("展開成功");
        assert_eq!(bytes, b"Hello, common_lib!");
    }
}
