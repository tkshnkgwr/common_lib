//! GUI / TUI / CLI 共通のパニックログ・致命的エラーログ自動保存モジュール。
//!
//! Windows のデスクトップ GUI ビルド（`#![windows_subsystem = "windows"]`）では
//! コンソールが存在しないため、パニックや初期化失敗が発生しても原因を確認できずに
//! 無言終了してしまいます。本モジュールは起動時に共通フックをインストールし、
//! パニック内容・発生箇所・バックトレースを指定ログディレクトリへ自動保存します。

use std::any::Any;
use std::backtrace::Backtrace;
use std::fs;
use std::io::Write;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// ログディレクトリ内に保持する最新クラッシュログファイル数の既定上限。
pub const DEFAULT_MAX_RETAINED_LOGS: usize = 20;

type HookCallback = Arc<dyn Fn() + Send + Sync + 'static>;
type OriginalPanicHook = Box<dyn Fn(&PanicHookInfo<'_>) + Send + Sync + 'static>;

/// パニックログ・致命的エラーログの出力先およびメタデータ設定。
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use common_lib::diagnostics::PanicLogConfig;
///
/// let cfg = PanicLogConfig::new("my-app", "1.0.0", PathBuf::from("./logs"))
///     .with_frontend("GUI")
///     .with_max_retained_logs(10);
/// assert_eq!(cfg.app_name, "my-app");
/// assert_eq!(cfg.frontend, "GUI");
/// assert_eq!(cfg.max_retained_logs, 10);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicLogConfig {
    /// アプリケーション名（レポート見出し・標準エラー出力のプレフィックスに使用）
    pub app_name: String,
    /// アプリケーションのバージョン文字列（呼び出し側の `env!("CARGO_PKG_VERSION")` 等）
    pub app_version: String,
    /// 起動元フロントエンド識別子（例: `"GUI"`, `"TUI"`, `"CLI"`）
    pub frontend: String,
    /// ログファイルの主保存先ディレクトリ
    pub log_dir: PathBuf,
    /// 主保存先への書き込みに失敗した際のフォールバックディレクトリ
    pub fallback_dir: PathBuf,
    /// 保持する最新クラッシュログ件数の上限
    pub max_retained_logs: usize,
}

impl PanicLogConfig {
    /// 必須メタデータとログ保存先ディレクトリから設定を生成します。
    ///
    /// フォールバック先は OS の一時ディレクトリ配下の `<app_name>_logs`、
    /// フロントエンド識別子は `"APP"`、最大保持件数は [`DEFAULT_MAX_RETAINED_LOGS`] に設定されます。
    pub fn new(
        app_name: impl Into<String>,
        app_version: impl Into<String>,
        log_dir: PathBuf,
    ) -> Self {
        let app_name = app_name.into();
        let safe_dir_name: String = app_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let fallback_dir = std::env::temp_dir().join(format!("{safe_dir_name}_logs"));

        Self {
            app_name,
            app_version: app_version.into(),
            frontend: "APP".to_string(),
            log_dir,
            fallback_dir,
            max_retained_logs: DEFAULT_MAX_RETAINED_LOGS,
        }
    }

    /// フロントエンド識別子（例: `"GUI"`, `"TUI"`, `"CLI"`）を設定します。
    pub fn with_frontend(mut self, frontend: impl Into<String>) -> Self {
        self.frontend = frontend.into();
        self
    }

    /// 主保存先への書き込み失敗時に使用するフォールバックディレクトリを設定します。
    pub fn with_fallback_dir(mut self, fallback_dir: PathBuf) -> Self {
        self.fallback_dir = fallback_dir;
        self
    }

    /// ディレクトリ内に保持するクラッシュログファイルの最大件数を設定します。
    pub fn with_max_retained_logs(mut self, max_retained_logs: usize) -> Self {
        self.max_retained_logs = max_retained_logs.max(1);
        self
    }
}

#[derive(Clone)]
struct HookRuntimeConfig {
    config: PanicLogConfig,
    pre_cleanup: Option<HookCallback>,
    post_hook: Option<HookCallback>,
}

static HOOK_INIT: Once = Once::new();
static ORIGINAL_HOOK: OnceLock<OriginalPanicHook> = OnceLock::new();
static HOOK_CONFIG: OnceLock<Mutex<HookRuntimeConfig>> = OnceLock::new();

/// 指定 UNIX 秒から UTC の年月日時分秒（`(year, month, day, hour, min, sec)`）を算出します。
fn utc_components_from_secs(secs: u64) -> (i64, u32, u32, u64, u64, u64) {
    let days = (secs / 86400) as i64;
    let day_secs = secs % 86400;
    let hour = day_secs / 3600;
    let min = (day_secs % 3600) / 60;
    let sec = day_secs % 60;

    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    (y, m, d, hour, min, sec)
}

/// 指定した UNIX エポック秒を UTC の `YYYY-MM-DD HH:MM:SS` 形式文字列に変換します。
///
/// # 引数
/// - `secs`: 1970-01-01 00:00:00 UTC からの経過秒数
///
/// # Examples
///
/// ```
/// use common_lib::diagnostics::format_utc_datetime_from_secs;
///
/// assert_eq!(format_utc_datetime_from_secs(0), "1970-01-01 00:00:00");
/// ```
pub fn format_utc_datetime_from_secs(secs: u64) -> String {
    let (y, m, d, hour, min, sec) = utc_components_from_secs(secs);
    format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}")
}

/// 現在の UNIX エポック時間（秒・ミリ秒）を取得します。
fn now_timestamp() -> (u64, u128) {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (dur.as_secs(), dur.as_millis() % 1000)
}

/// 人間向け UTC 時刻とファイル名用のコンパクトな UTC タイムスタンプ（`YYYYMMDD-HHMMSS-mmm`）を生成します。
fn compact_timestamp_from_now() -> (String, String) {
    let (secs, millis) = now_timestamp();
    let (y, m, d, hour, min, sec) = utc_components_from_secs(secs);
    let human = format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}");
    let compact = format!("{y:04}{m:02}{d:02}-{hour:02}{min:02}{sec:02}-{millis:03}");
    (human, compact)
}

/// パニックペイロードから人間が読めるメッセージ文字列を抽出します。
fn extract_panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

/// レポート本文生成用のパラメータ集合。
struct ReportBodyArgs<'a> {
    title: &'a str,
    timestamp_utc: &'a str,
    version: &'a str,
    frontend: &'a str,
    message: &'a str,
    location: Option<&'a str>,
    thread_name: Option<&'a str>,
    backtrace: &'a str,
}

/// パニック発生時の構造化レポート本文を生成します。
pub fn format_panic_report(
    cfg: &PanicLogConfig,
    message: &str,
    location: Option<&str>,
    thread_name: Option<&str>,
    backtrace: &str,
) -> String {
    let (human_ts, _) = compact_timestamp_from_now();
    let title = format!("{} Panic Report", cfg.app_name);
    format_report_body(&ReportBodyArgs {
        title: &title,
        timestamp_utc: &human_ts,
        version: &cfg.app_version,
        frontend: &cfg.frontend,
        message,
        location,
        thread_name,
        backtrace,
    })
}

/// 致命的エラー（`main` の `Err` 終了等）の構造化レポート本文を生成します。
pub fn format_fatal_error_report(cfg: &PanicLogConfig, error_message: &str) -> String {
    let (human_ts, _) = compact_timestamp_from_now();
    let backtrace = Backtrace::force_capture().to_string();
    let title = format!("{} Fatal Error Report", cfg.app_name);
    format_report_body(&ReportBodyArgs {
        title: &title,
        timestamp_utc: &human_ts,
        version: &cfg.app_version,
        frontend: &cfg.frontend,
        message: error_message,
        location: None,
        thread_name: std::thread::current().name(),
        backtrace: &backtrace,
    })
}

fn format_report_body(args: &ReportBodyArgs<'_>) -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let pid = std::process::id();
    let thread_disp = args.thread_name.unwrap_or("<unnamed>");
    let location_disp = args.location.unwrap_or("<unknown>");

    format!(
        "=== {title} ===\n\
         Timestamp (UTC): {timestamp_utc}\n\
         Version        : {version}\n\
         Frontend       : {frontend}\n\
         OS / Arch      : {os} / {arch}\n\
         PID            : {pid}\n\
         Thread         : {thread_disp}\n\
         Location       : {location_disp}\n\
         Message        : {message}\n\
         \n\
         --- Backtrace ---\n\
         {backtrace}\n",
        title = args.title,
        timestamp_utc = args.timestamp_utc,
        version = args.version,
        frontend = args.frontend,
        message = args.message,
        backtrace = args.backtrace,
    )
}

fn is_crash_log_file_name(name: &str) -> bool {
    (name.starts_with("panic-") || name.starts_with("fatal-")) && name.ends_with(".log")
}

/// 指定ディレクトリ内のクラッシュログを最新 `max_files` 件に整理します。
fn cleanup_old_logs(dir: &Path, max_files: usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut logs: Vec<(SystemTime, String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_crash_log_file_name(&name) {
                return None;
            }
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            Some((modified, name, path))
        })
        .collect();

    if logs.len() <= max_files {
        return;
    }

    logs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    for (_, _, old_path) in logs.into_iter().skip(max_files) {
        let _ = fs::remove_file(old_path);
    }
}

fn write_report_file(
    dir: &Path,
    prefix: &str,
    body: &str,
    max_retained_logs: usize,
) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let (_, compact_ts) = compact_timestamp_from_now();
    let pid = std::process::id();

    let mut last_err = None;
    for seq in 0..16u32 {
        let file_name = if seq == 0 {
            format!("{prefix}-{compact_ts}-{pid}.log")
        } else {
            format!("{prefix}-{compact_ts}-{pid}-{seq}.log")
        };
        let path = dir.join(&file_name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                file.write_all(body.as_bytes())?;
                let _ = file.flush();
                cleanup_old_logs(dir, max_retained_logs);
                return Ok(path);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                last_err = Some(err);
                continue;
            }
            Err(err) => return Err(err),
        }
    }

    Err(last_err.unwrap_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "failed to allocate unique crash log file name",
        )
    }))
}

/// パニックレポートを指定ディレクトリへ書き出します。
///
/// 書き出し先ディレクトリが存在しない場合は自動作成し、保持上限（`cfg.max_retained_logs` 件）を
/// 超えた古いクラッシュログを自動的に削除します。
///
/// # Errors
/// ディレクトリ作成またはファイル書き込みに失敗した場合に [`std::io::Error`] を返します。
pub fn write_panic_report_to_dir(
    dir: &Path,
    cfg: &PanicLogConfig,
    message: &str,
    location: Option<&str>,
    thread_name: Option<&str>,
    backtrace: &str,
) -> std::io::Result<PathBuf> {
    let body = format_panic_report(cfg, message, location, thread_name, backtrace);
    write_report_file(dir, "panic", &body, cfg.max_retained_logs)
}

/// 致命的エラーレポートを指定ディレクトリへ書き出します。
///
/// # Errors
/// ディレクトリ作成またはファイル書き込みに失敗した場合に [`std::io::Error`] を返します。
pub fn record_fatal_error_to_dir(
    dir: &Path,
    cfg: &PanicLogConfig,
    error_message: &str,
) -> std::io::Result<PathBuf> {
    let body = format_fatal_error_report(cfg, error_message);
    write_report_file(dir, "fatal", &body, cfg.max_retained_logs)
}

/// 致命的エラーを設定されたログディレクトリへ保存します。
///
/// 主保存先（`cfg.log_dir`）への書き込みに失敗した場合は、フォールバック先（`cfg.fallback_dir`）
/// への保存を試みます。保存できた場合はファイルパスを返します。
pub fn record_fatal_error(cfg: &PanicLogConfig, error_message: &str) -> Option<PathBuf> {
    if let Ok(path) = record_fatal_error_to_dir(&cfg.log_dir, cfg, error_message) {
        return Some(path);
    }
    record_fatal_error_to_dir(&cfg.fallback_dir, cfg, error_message).ok()
}

fn save_panic_from_hook(cfg: &PanicLogConfig, panic_info: &PanicHookInfo<'_>) -> Option<PathBuf> {
    let message = extract_panic_message(panic_info.payload());
    let location = panic_info
        .location()
        .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()));
    let current_thread = std::thread::current();
    let thread_name = current_thread.name();
    let backtrace = Backtrace::force_capture().to_string();

    if let Ok(path) = write_panic_report_to_dir(
        &cfg.log_dir,
        cfg,
        &message,
        location.as_deref(),
        thread_name,
        &backtrace,
    ) {
        return Some(path);
    }

    write_panic_report_to_dir(
        &cfg.fallback_dir,
        cfg,
        &message,
        location.as_deref(),
        thread_name,
        &backtrace,
    )
    .ok()
}

fn ensure_hook_registered(
    config: PanicLogConfig,
    pre_cleanup: Option<HookCallback>,
    post_hook: Option<HookCallback>,
) {
    let state = HOOK_CONFIG.get_or_init(|| {
        Mutex::new(HookRuntimeConfig {
            config: config.clone(),
            pre_cleanup: pre_cleanup.clone(),
            post_hook: post_hook.clone(),
        })
    });

    match state.lock() {
        Ok(mut guard) => {
            guard.config = config;
            guard.pre_cleanup = pre_cleanup;
            guard.post_hook = post_hook;
        }
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            guard.config = config;
            guard.pre_cleanup = pre_cleanup;
            guard.post_hook = post_hook;
        }
    }

    HOOK_INIT.call_once(|| {
        let taken = std::panic::take_hook();
        let _ = ORIGINAL_HOOK.set(taken);
        std::panic::set_hook(Box::new(|panic_info| {
            let runtime = HOOK_CONFIG.get().map(|cfg_lock| {
                let guard = match cfg_lock.lock() {
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(),
                };
                guard.clone()
            });

            if let Some(rt) = runtime {
                if let Some(cleanup) = rt.pre_cleanup {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cleanup()));
                }

                if let Some(path) = save_panic_from_hook(&rt.config, panic_info) {
                    let _ = writeln!(
                        std::io::stderr(),
                        "[{}] パニックログを保存しました: {}",
                        rt.config.app_name,
                        path.display()
                    );
                }

                if let Some(post) = rt.post_hook {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| post()));
                }
            }

            if let Some(original) = ORIGINAL_HOOK.get() {
                original(panic_info);
            }
        }));
    });
}

/// 共通パニックフックをインストールします。
///
/// パニック発生時に、メッセージ・発生箇所・バックトレース・アプリバージョン等を
/// `cfg.log_dir`（失敗時は `cfg.fallback_dir`）へ自動保存してから、
/// 既存の標準パニックフックへ処理を委譲します。
///
/// 同じプロセス内で複数回呼び出してもフックは二重登録されず、設定のみ安全に更新されます。
///
/// # 副作用
/// プロセスグローバルなパニックフック（`std::panic::set_hook`）を登録・更新します。
pub fn install_panic_hook(cfg: PanicLogConfig) {
    ensure_hook_registered(cfg, None, None);
}

/// 前処理・後処理コールバック付きの共通パニックフックをインストールします。
///
/// - `pre_cleanup`: ログのファイル出力や標準エラー出力の直前に実行（例: TUI の Raw モード解除）
/// - `post_hook`: パニックログ保存直後に実行（例: アプリ固有の未保存データ緊急退避）
///
/// # 副作用
/// プロセスグローバルなパニックフックを登録し、実行時設定およびコールバックを更新します。
pub fn install_panic_hook_with_hooks<Pre, Post>(
    cfg: PanicLogConfig,
    pre_cleanup: Option<Pre>,
    post_hook: Option<Post>,
) where
    Pre: Fn() + Send + Sync + 'static,
    Post: Fn() + Send + Sync + 'static,
{
    let pre = pre_cleanup.map(|f| Arc::new(f) as HookCallback);
    let post = post_hook.map(|f| Arc::new(f) as HookCallback);
    ensure_hook_registered(cfg, pre, post);
}

/// 登録されているパニック時前処理クリーンアップ（TUI ターミナル復元など）を解除します。
///
/// ログ保存フックおよび `post_hook` は維持されます。
pub fn clear_panic_cleanup() {
    if let Some(cfg_lock) = HOOK_CONFIG.get() {
        let mut guard = match cfg_lock.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.pre_cleanup = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_utc_datetime_from_secs() {
        assert_eq!(format_utc_datetime_from_secs(0), "1970-01-01 00:00:00");
        // 2024-02-29 12:34:56 UTC (うるう年)
        assert_eq!(
            format_utc_datetime_from_secs(1709210096),
            "2024-02-29 12:34:56"
        );
    }

    #[test]
    fn test_format_panic_report_contains_metadata() {
        let cfg = PanicLogConfig::new("sample-app", "2.3.4", PathBuf::from("./logs"))
            .with_frontend("GUI");
        let report = format_panic_report(
            &cfg,
            "something went wrong",
            Some("src/main.rs:42:5"),
            Some("main"),
            "stack frame 0",
        );

        assert!(report.contains("=== sample-app Panic Report ==="));
        assert!(report.contains("Version        : 2.3.4"));
        assert!(report.contains("Frontend       : GUI"));
        assert!(report.contains("Location       : src/main.rs:42:5"));
        assert!(report.contains("Thread         : main"));
        assert!(report.contains("Message        : something went wrong"));
        assert!(report.contains("stack frame 0"));
    }

    #[test]
    fn test_write_and_rotate_logs() {
        let temp = tempfile::tempdir().expect("tempdir 作成成功");
        let cfg = PanicLogConfig::new("rotate-app", "1.0.0", temp.path().to_path_buf())
            .with_max_retained_logs(3);

        for i in 0..5 {
            let path = write_panic_report_to_dir(
                temp.path(),
                &cfg,
                &format!("panic #{i}"),
                None,
                None,
                "bt",
            )
            .expect("書き込み成功");
            assert!(path.exists());
        }

        let log_count = fs::read_dir(temp.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".log"))
            .count();
        assert_eq!(log_count, 3, "最大保持件数3件にローテーションされること");
    }

    #[test]
    fn test_record_fatal_error_writes_file() {
        let temp = tempfile::tempdir().expect("tempdir 作成成功");
        let cfg = PanicLogConfig::new("fatal-app", "0.9.0", temp.path().to_path_buf())
            .with_frontend("CLI");

        let saved = record_fatal_error(&cfg, "cannot open config").expect("保存成功");
        assert!(saved.exists());
        let content = fs::read_to_string(&saved).unwrap();
        assert!(content.contains("=== fatal-app Fatal Error Report ==="));
        assert!(content.contains("cannot open config"));
    }
}
