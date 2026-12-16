//! Windows エクスプローラー連携（右クリック「〇〇で開く」＆「送る (SendTo)」）モジュール。
//!
//! 管理者権限（UAC）を必要とせず、ユーザー領域（`HKCU\Software\Classes` および
//! `%APPDATA%\Microsoft\Windows\SendTo`）に対して登録・解除を行います。
//! Windows 以外の環境では安全なスタブとして動作します。

/// ハイブリッド方式で個別登録する既定の主要テキスト・開発系拡張子一覧。
pub const DEFAULT_TEXT_FILE_EXTENSIONS: &[&str] = &[
    ".rs", ".md", ".toml", ".yaml", ".yml", ".json", ".py", ".js", ".ts", ".tsx", ".jsx", ".html",
    ".css", ".csv", ".tsv", ".sql", ".sh", ".ps1", ".bat", ".cmd", ".c", ".h", ".cpp", ".hpp",
    ".java", ".go", ".rb", ".xml", ".ini", ".conf", ".cfg", ".log", ".env", ".txt",
];

/// エクスプローラー連携の対象アプリケーション設定。
///
/// # Examples
///
/// ```
/// use common_lib::desktop::shell_integration::ShellAppConfig;
///
/// let cfg = ShellAppConfig::for_text_app("MyEditor", "my-editor.exe", "MyEditor で開く");
/// assert_eq!(cfg.menu_key_name, "OpenWithMyEditor");
/// assert_eq!(cfg.sendto_shortcut_name, "MyEditor.lnk");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellAppConfig {
    /// レジストリの `shell\<key>` に登録する一意キー名（例: `"OpenWithMyApp"`）
    pub menu_key_name: String,
    /// 右クリックメニューに表示するラベル（例: `"MyApp で開く"`）
    pub menu_label: String,
    /// `Applications\<exe>` および `OpenWithList\<exe>` に登録する実行ファイル名（例: `"my-app.exe"`）
    pub app_exe_key: String,
    /// 「プログラムから開く」に表示するアプリケーション名（例: `"MyApp"`）
    pub app_friendly_name: String,
    /// `SendTo` フォルダに作成するショートカットファイル名（例: `"MyApp.lnk"`）
    pub sendto_shortcut_name: String,
    /// 個別関連付けする拡張子一覧（ドット始まり、例: `".txt"`, `".rs"`）
    pub file_extensions: Vec<String>,
    /// `SystemFileAssociations\text` への汎用テキスト関連付けも含めるか
    pub include_text_association: bool,
}

impl ShellAppConfig {
    /// テキスト・開発系アプリ向けの標準設定を生成します。
    pub fn for_text_app(
        app_friendly_name: impl Into<String>,
        app_exe_key: impl Into<String>,
        menu_label: impl Into<String>,
    ) -> Self {
        let friendly = app_friendly_name.into();
        let safe_key: String = friendly
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let safe_key = if safe_key.is_empty() {
            "App".to_string()
        } else {
            safe_key
        };
        let menu_key_name = format!("OpenWith{safe_key}");
        let sendto_shortcut_name = format!("{friendly}.lnk");

        Self {
            menu_key_name,
            menu_label: menu_label.into(),
            app_exe_key: app_exe_key.into(),
            app_friendly_name: friendly,
            sendto_shortcut_name,
            file_extensions: DEFAULT_TEXT_FILE_EXTENSIONS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            include_text_association: true,
        }
    }

    /// 対象拡張子リストを明示的に差し替えます。
    pub fn with_extensions<I, S>(mut self, exts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.file_extensions = exts.into_iter().map(Into::into).collect();
        self
    }
}

/// エクスプローラー連携の現在の有効/無効状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShellIntegrationState {
    /// ファイル右クリックメニューに「〇〇で開く」を表示するか
    pub open_file_context_menu: bool,
    /// フォルダ右クリックメニューに「〇〇で開く」を表示するか
    pub open_folder_context_menu: bool,
    /// 「送る (SendTo)」メニューにショートカットを追加するか
    pub send_to_menu: bool,
}

/// 現在の OS でエクスプローラー連携機能がサポートされているかを返します。
pub fn is_supported() -> bool {
    cfg!(target_os = "windows")
}

#[cfg(target_os = "windows")]
mod imp {
    use super::{ShellAppConfig, ShellIntegrationState};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn open_with_list_subkeys(cfg: &ShellAppConfig) -> Vec<String> {
        let mut keys = Vec::with_capacity(cfg.file_extensions.len() + 1);
        if cfg.include_text_association {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\text\\OpenWithList\\{}",
                cfg.app_exe_key
            ));
        }
        for ext in &cfg.file_extensions {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\{ext}\\OpenWithList\\{}",
                cfg.app_exe_key
            ));
        }
        keys
    }

    fn register_open_with_application(
        hkcu: &RegKey,
        cfg: &ShellAppConfig,
        exe_path: &Path,
    ) -> Result<(), String> {
        let app_subkey = format!("Software\\Classes\\Applications\\{}", cfg.app_exe_key);
        let (app_key, _) = hkcu
            .create_subkey(&app_subkey)
            .map_err(|e| format!("Applications レジストリ作成失敗: {e}"))?;
        let exe_str = exe_path.to_string_lossy();
        app_key
            .set_value("FriendlyAppName", &cfg.app_friendly_name)
            .map_err(|e| format!("FriendlyAppName 設定失敗: {e}"))?;

        let (icon_key, _) = app_key
            .create_subkey("DefaultIcon")
            .map_err(|e| format!("DefaultIcon 作成失敗: {e}"))?;
        icon_key
            .set_value("", &format!("\"{exe_str}\",0"))
            .map_err(|e| format!("DefaultIcon 設定失敗: {e}"))?;

        let (cmd_key, _) = app_key
            .create_subkey("shell\\open\\command")
            .map_err(|e| format!("Applications command 作成失敗: {e}"))?;
        cmd_key
            .set_value("", &format!("\"{exe_str}\" \"%1\""))
            .map_err(|e| format!("Applications command 設定失敗: {e}"))?;

        let (types_key, _) = app_key
            .create_subkey("SupportedTypes")
            .map_err(|e| format!("SupportedTypes 作成失敗: {e}"))?;
        for ext in &cfg.file_extensions {
            types_key
                .set_value(ext, &"")
                .map_err(|e| format!("SupportedTypes 設定失敗 ({ext}): {e}"))?;
        }

        for subkey in open_with_list_subkeys(cfg) {
            hkcu.create_subkey(&subkey)
                .map_err(|e| format!("OpenWithList 作成失敗 ({subkey}): {e}"))?;
        }
        Ok(())
    }

    fn unregister_open_with_application(hkcu: &RegKey, cfg: &ShellAppConfig) -> Result<(), String> {
        let app_subkey = format!("Software\\Classes\\Applications\\{}", cfg.app_exe_key);
        delete_shell_key_if_exists(hkcu, &app_subkey)?;
        for subkey in open_with_list_subkeys(cfg) {
            delete_shell_key_if_exists(hkcu, &subkey)?;
        }
        Ok(())
    }

    fn file_context_menu_subkeys(cfg: &ShellAppConfig) -> Vec<String> {
        let mut keys = Vec::with_capacity(cfg.file_extensions.len() + 1);
        if cfg.include_text_association {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\text\\shell\\{}",
                cfg.menu_key_name
            ));
        }
        for ext in &cfg.file_extensions {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\{ext}\\shell\\{}",
                cfg.menu_key_name
            ));
        }
        keys
    }

    fn folder_context_menu_subkeys(cfg: &ShellAppConfig) -> [String; 2] {
        [
            format!("Software\\Classes\\Directory\\shell\\{}", cfg.menu_key_name),
            format!(
                "Software\\Classes\\Directory\\Background\\shell\\{}",
                cfg.menu_key_name
            ),
        ]
    }

    fn send_to_shortcut_path(cfg: &ShellAppConfig) -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("SendTo")
                .join(&cfg.sendto_shortcut_name),
        )
    }

    fn register_shell_key(
        hkcu: &RegKey,
        cfg: &ShellAppConfig,
        subkey: &str,
        exe_path: &Path,
        arg_placeholder: &str,
    ) -> Result<(), String> {
        let (key, _) = hkcu
            .create_subkey(subkey)
            .map_err(|e| format!("レジストリ作成失敗 ({subkey}): {e}"))?;
        let exe_str = exe_path.to_string_lossy();
        key.set_value("", &cfg.menu_label)
            .map_err(|e| format!("メニュー名設定失敗 ({subkey}): {e}"))?;
        key.set_value("Icon", &format!("\"{exe_str}\",0"))
            .map_err(|e| format!("アイコン設定失敗 ({subkey}): {e}"))?;

        let (cmd_key, _) = key
            .create_subkey("command")
            .map_err(|e| format!("commandキー作成失敗 ({subkey}): {e}"))?;
        cmd_key
            .set_value("", &format!("\"{exe_str}\" \"{arg_placeholder}\""))
            .map_err(|e| format!("コマンド設定失敗 ({subkey}): {e}"))?;
        Ok(())
    }

    fn delete_shell_key_if_exists(hkcu: &RegKey, subkey: &str) -> Result<(), String> {
        match hkcu.delete_subkey_all(subkey) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("レジストリ削除失敗 ({subkey}): {e}")),
        }
    }

    fn create_sendto_shortcut(lnk_path: &Path, exe_path: &Path) -> Result<(), String> {
        if let Some(parent) = lnk_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("SendTo ディレクトリ作成失敗: {e}"))?;
        }
        let lnk_escaped = lnk_path.to_string_lossy().replace('\'', "''");
        let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$ws = New-Object -ComObject WScript.Shell; \
             $sc = $ws.CreateShortcut('{lnk_escaped}'); \
             $sc.TargetPath = '{exe_escaped}'; \
             $sc.IconLocation = '{exe_escaped},0'; \
             $sc.Save()"
        );
        let status = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("SendTo ショートカット作成コマンド起動失敗: {e}"))?;
        if !status.success() {
            return Err(format!(
                "SendTo ショートカット作成に失敗しました (exit={status})"
            ));
        }
        Ok(())
    }

    pub(super) fn detect_current_state(cfg: &ShellAppConfig) -> ShellIntegrationState {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let file_key = file_context_menu_subkeys(cfg).into_iter().next();
        let folder_key = format!("Software\\Classes\\Directory\\shell\\{}", cfg.menu_key_name);

        ShellIntegrationState {
            open_file_context_menu: file_key.is_some_and(|k| hkcu.open_subkey(&k).is_ok()),
            open_folder_context_menu: hkcu.open_subkey(&folder_key).is_ok(),
            send_to_menu: send_to_shortcut_path(cfg).is_some_and(|p| p.exists()),
        }
    }

    pub(super) fn apply_state(
        cfg: &ShellAppConfig,
        state: &ShellIntegrationState,
    ) -> Result<(), String> {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("実行ファイルパスの取得に失敗しました: {e}"))?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        for subkey in file_context_menu_subkeys(cfg) {
            if state.open_file_context_menu {
                register_shell_key(&hkcu, cfg, &subkey, &exe_path, "%1")?;
            } else {
                delete_shell_key_if_exists(&hkcu, &subkey)?;
            }
        }
        if state.open_file_context_menu {
            register_open_with_application(&hkcu, cfg, &exe_path)?;
        } else {
            unregister_open_with_application(&hkcu, cfg)?;
        }

        let [dir_key, bg_key] = folder_context_menu_subkeys(cfg);
        if state.open_folder_context_menu {
            register_shell_key(&hkcu, cfg, &dir_key, &exe_path, "%1")?;
            register_shell_key(&hkcu, cfg, &bg_key, &exe_path, "%V")?;
        } else {
            delete_shell_key_if_exists(&hkcu, &dir_key)?;
            delete_shell_key_if_exists(&hkcu, &bg_key)?;
        }

        if let Some(lnk_path) = send_to_shortcut_path(cfg) {
            if state.send_to_menu {
                create_sendto_shortcut(&lnk_path, &exe_path)?;
            } else if lnk_path.exists() {
                std::fs::remove_file(&lnk_path)
                    .map_err(|e| format!("SendTo ショートカット削除失敗: {e}"))?;
            }
        }

        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::{ShellAppConfig, ShellIntegrationState};

    pub(super) fn detect_current_state(_cfg: &ShellAppConfig) -> ShellIntegrationState {
        ShellIntegrationState::default()
    }

    pub(super) fn apply_state(
        _cfg: &ShellAppConfig,
        _state: &ShellIntegrationState,
    ) -> Result<(), String> {
        Ok(())
    }
}

/// OS 側の実状態（レジストリキーおよび SendTo ショートカットの有無）を読み取ります。
pub fn detect_current_state(cfg: &ShellAppConfig) -> ShellIntegrationState {
    imp::detect_current_state(cfg)
}

/// 指定されたエクスプローラー連携状態を OS へ反映します。
///
/// # Errors
/// レジストリ操作や SendTo ショートカットの作成・削除に失敗した場合にエラーメッセージを返します。
pub fn apply_state(cfg: &ShellAppConfig, state: &ShellIntegrationState) -> Result<(), String> {
    imp::apply_state(cfg, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_extensions_are_dot_prefixed() {
        assert!(DEFAULT_TEXT_FILE_EXTENSIONS.contains(&".rs"));
        assert!(DEFAULT_TEXT_FILE_EXTENSIONS.contains(&".md"));
        assert!(DEFAULT_TEXT_FILE_EXTENSIONS.contains(&".txt"));
        assert!(
            DEFAULT_TEXT_FILE_EXTENSIONS
                .iter()
                .all(|e| e.starts_with('.'))
        );
    }

    #[test]
    fn test_shell_app_config_builder() {
        let cfg = ShellAppConfig::for_text_app("SampleTool", "sample.exe", "SampleTool で開く")
            .with_extensions([".csv", ".tsv"]);
        assert_eq!(cfg.menu_key_name, "OpenWithSampleTool");
        assert_eq!(cfg.sendto_shortcut_name, "SampleTool.lnk");
        assert_eq!(cfg.file_extensions, vec![".csv", ".tsv"]);
    }
}
