//! # diagnostics
//!
//! アプリケーションの診断・障害調査を支援する共通ユーティリティを提供します。
//! - [`panic_log`]: GUI / TUI / CLI 共通のパニックログ・致命的エラーログ自動保存およびローテーション

pub mod panic_log;

pub use panic_log::{
    DEFAULT_MAX_RETAINED_LOGS, PanicLogConfig, clear_panic_cleanup, format_fatal_error_report,
    format_panic_report, format_utc_datetime_from_secs, install_panic_hook,
    install_panic_hook_with_hooks, record_fatal_error, record_fatal_error_to_dir,
    write_panic_report_to_dir,
};
