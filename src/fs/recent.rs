//! 最近使ったファイル (MRU: Most Recently Used) およびお気に入りファイル管理モジュール。
//!
//! 開いたファイルの履歴とピン留めお気に入りファイルをテキスト形式で永続化し、
//! クイックアクセス機能を提供します。

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

/// デフォルトの履歴最大保持件数。
pub const DEFAULT_MAX_RECENT: usize = 30;

/// 最近使ったファイル (MRU) およびお気に入りファイルの履歴マネージャ。
///
/// ファイルオープン履歴の先頭追加・重複自動整列・最大保持件数制御、
/// およびお気に入りファイルのピン留め・ファイル保存・読み込み機能を提供します。
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use common_lib::fs::RecentManager;
///
/// let mut mgr = RecentManager::new();
/// mgr.add_recent(PathBuf::from("main.rs"));
/// assert_eq!(mgr.recent_files.len(), 1);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecentManager {
    /// 最近使ったファイル一覧（先頭が最新）
    pub recent_files: Vec<PathBuf>,
    /// お気に入り（ピン留め）ファイル一覧
    pub favorite_files: Vec<PathBuf>,
    /// 履歴の最大保持件数
    pub max_recent: usize,
}

impl RecentManager {
    /// デフォルト設定（最大履歴保持数 30 件）でマネージャを新規生成します。
    ///
    /// # Examples
    ///
    /// ```
    /// use common_lib::fs::RecentManager;
    ///
    /// let mgr = RecentManager::new();
    /// assert_eq!(mgr.max_recent, 30);
    /// assert!(mgr.recent_files.is_empty());
    /// ```
    pub fn new() -> Self {
        Self::with_max_recent(DEFAULT_MAX_RECENT)
    }

    /// 最大保持件数を指定してマネージャを新規生成します。
    pub fn with_max_recent(max_recent: usize) -> Self {
        Self {
            recent_files: Vec::new(),
            favorite_files: Vec::new(),
            max_recent,
        }
    }

    /// 最近使ったファイル一覧に指定パスを追加します。
    ///
    /// 既に一覧内に存在するパスの場合は先頭に移動（昇格）され、
    /// 保持件数が `max_recent` を超過した場合は末尾の古い履歴が自動的に切り詰められます。
    pub fn add_recent(&mut self, path: PathBuf) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        if self.recent_files.len() > self.max_recent {
            self.recent_files.truncate(self.max_recent);
        }
    }

    /// 最近使ったファイル一覧から指定パスを削除します。
    pub fn remove_recent(&mut self, path: &Path) {
        self.recent_files.retain(|p| p != path);
    }

    /// 指定パスのお気に入り登録状態をトグル（切り替え）します。
    ///
    /// 登録済みの場合は解除して `false` を返し、未登録の場合は末尾に追加して `true` を返します。
    pub fn toggle_favorite(&mut self, path: PathBuf) -> bool {
        if let Some(idx) = self.favorite_files.iter().position(|p| p == &path) {
            self.favorite_files.remove(idx);
            false
        } else {
            self.favorite_files.push(path);
            true
        }
    }

    /// 指定パスがお気に入りに登録されているかどうかを判定します。
    pub fn is_favorite(&self, path: &Path) -> bool {
        self.favorite_files.iter().any(|p| p == path)
    }

    /// 設定ファイルから履歴・お気に入りファイル一覧を読み込みます。
    ///
    /// ファイルが存在しない場合はエラーとせず何もしません。
    ///
    /// # Errors
    /// ファイルのオープンや読み込み中に I/O エラーが発生した場合に [`io::Error`] を返します。
    pub fn load_from_file(&mut self, path: &Path) -> io::Result<()> {
        if !path.exists() {
            return Ok(());
        }

        let file = fs::File::open(path)?;
        let reader = BufReader::new(file);

        let mut current_section = "";
        self.recent_files.clear();
        self.favorite_files.clear();

        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if trimmed == "[favorites]" {
                current_section = "favorites";
                continue;
            } else if trimmed == "[recent]" {
                current_section = "recent";
                continue;
            }

            let path_buf = PathBuf::from(trimmed);
            match current_section {
                "favorites" if !self.favorite_files.contains(&path_buf) => {
                    self.favorite_files.push(path_buf);
                }
                "recent"
                    if !self.recent_files.contains(&path_buf)
                        && self.recent_files.len() < self.max_recent =>
                {
                    self.recent_files.push(path_buf);
                }
                _ => {}
            }
        }

        Ok(())
    }

    /// 履歴・お気に入りファイル一覧を設定ファイルへ書き出します。
    ///
    /// 出力先ディレクトリが存在しない場合は自動的に作成されます。
    ///
    /// # Errors
    /// 親ディレクトリの作成失敗やファイル書き込み権限不足等の場合に [`io::Error`] を返します。
    pub fn save_to_file(&self, path: &Path) -> io::Result<()> {
        self.save_to_file_with_header(path, "recent & favorite files")
    }

    /// 任意の先頭コメントヘッダーを付けて履歴・お気に入りファイル一覧を書き出します。
    ///
    /// # Errors
    /// 親ディレクトリの作成失敗やファイル書き込みに失敗した場合に [`io::Error`] を返します。
    pub fn save_to_file_with_header(&self, path: &Path, header_comment: &str) -> io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut file = fs::File::create(path)?;
        let safe_header = header_comment.replace(['\r', '\n'], " ");
        writeln!(file, "# {safe_header}")?;
        writeln!(file, "[favorites]")?;
        for p in &self.favorite_files {
            writeln!(file, "{}", p.display())?;
        }
        writeln!(file)?;
        writeln!(file, "[recent]")?;
        for p in &self.recent_files {
            writeln!(file, "{}", p.display())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recent_manager_add_and_truncate() {
        let mut mgr = RecentManager::with_max_recent(3);

        mgr.add_recent(PathBuf::from("a.txt"));
        mgr.add_recent(PathBuf::from("b.txt"));
        mgr.add_recent(PathBuf::from("c.txt"));
        mgr.add_recent(PathBuf::from("d.txt"));

        assert_eq!(mgr.recent_files.len(), 3);
        assert_eq!(mgr.recent_files[0], PathBuf::from("d.txt"));
        assert_eq!(mgr.recent_files[1], PathBuf::from("c.txt"));
        assert_eq!(mgr.recent_files[2], PathBuf::from("b.txt"));

        // 再度 b.txt を開いたら先頭に移動
        mgr.add_recent(PathBuf::from("b.txt"));
        assert_eq!(mgr.recent_files.len(), 3);
        assert_eq!(mgr.recent_files[0], PathBuf::from("b.txt"));
    }

    #[test]
    fn test_recent_manager_toggle_favorite() {
        let mut mgr = RecentManager::new();
        let path = PathBuf::from("fav.txt");

        assert!(!mgr.is_favorite(&path));
        assert!(mgr.toggle_favorite(path.clone()));
        assert!(mgr.is_favorite(&path));

        assert!(!mgr.toggle_favorite(path.clone()));
        assert!(!mgr.is_favorite(&path));
    }

    #[test]
    fn test_recent_manager_save_and_load() {
        let temp = tempfile::tempdir().expect("tempdir 作成成功");
        let file_path = temp.path().join("recent.txt");

        let mut mgr = RecentManager::new();
        mgr.add_recent(PathBuf::from("/path/to/one.rs"));
        mgr.add_recent(PathBuf::from("/path/to/two.rs"));
        mgr.toggle_favorite(PathBuf::from("/path/to/fav.rs"));

        mgr.save_to_file(&file_path).unwrap();

        let mut loaded = RecentManager::new();
        loaded.load_from_file(&file_path).unwrap();

        assert_eq!(
            loaded.favorite_files,
            vec![PathBuf::from("/path/to/fav.rs")]
        );
        assert_eq!(
            loaded.recent_files,
            vec![
                PathBuf::from("/path/to/two.rs"),
                PathBuf::from("/path/to/one.rs")
            ]
        );
    }
}
