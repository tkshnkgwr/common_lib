//! # desktop
//!
//! デスクトップアプリケーション向けのユーティリティ機能を提供します。
//! 主に、Named Mutex を使用したアプリケーションの二重起動防止機能、egui 日本語フォント設定、
//! egui 単色線画ベクターアイコン描画、Windows トースト通知およびシステム効果音の再生機能を提供します。

use crate::Result;

#[cfg(feature = "egui")]
pub mod font;
pub mod ime;
#[cfg(feature = "windows_shell")]
pub mod shell_integration;
pub mod toast;
#[cfg(feature = "egui")]
pub mod ui_icons;
#[cfg(feature = "window_state")]
pub mod window_state;

#[cfg(feature = "egui")]
pub use font::setup_japanese_fonts;
pub use ime::{get_ime_open_status, set_ime_open_status};
#[cfg(feature = "windows_shell")]
pub use shell_integration::{DEFAULT_TEXT_FILE_EXTENSIONS, ShellAppConfig, ShellIntegrationState};
pub use toast::{SoundType, play_system_sound, show_toast};
#[cfg(feature = "egui")]
pub use ui_icons::{
    UiIcon, paint_ui_icon, ui_icon, ui_icon_button, ui_icon_button_colored, ui_icon_heading,
    ui_icon_selectable,
};
#[cfg(feature = "window_state")]
pub use window_state::{RectBounds, WindowConstraints, WindowState, get_current_screen_bounds};

/// 指定された名前の Named Mutex を用いてアプリの二重起動をチェックします。
/// すでに別のインスタンスが起動している場合、[`crate::Error::AlreadyRunning`] を返します。
/// プラットフォームが Windows 以外の場合、何も行わず `Ok(())` を返します。
pub fn check_single_instance(mutex_name: &str, app_name: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
        use windows::Win32::System::Threading::CreateMutexW;
        use windows::core::HSTRING;

        // SAFETY: Win32 `CreateMutexW` に有効な `HSTRING` を渡し、重複時は直ちに `CloseHandle` で解放する。
        unsafe {
            let name = HSTRING::from(mutex_name);
            let handle = CreateMutexW(None, false, &name)
                .map_err(|e| crate::Error::MutexCreation(format!("{:?}", e)))?;

            if handle.is_invalid() {
                return Err(crate::Error::MutexCreation(
                    "Invalid handle returned".to_string(),
                ));
            }

            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return Err(crate::Error::AlreadyRunning(app_name.to_string()));
            }
            // 成功した場合、プロセス終了までMutexを保持し続けるために CloseHandle は呼ばない
            let _ = handle;
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = mutex_name;
        let _ = app_name;
    }
    Ok(())
}

// Windowsデスクトップアプリ向けのユーティリティ
#[cfg(all(target_os = "windows", feature = "windows_desktop"))]
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
#[cfg(all(target_os = "windows", feature = "windows_desktop"))]
use windows::Win32::System::Threading::CreateMutexW;

/// 単一インスタンスを保証するためのガード構造体。
///
/// この構造体がスコープから外れる（ドロップされる）と、確保していた Mutex が自動的に解放されます。
#[cfg(all(target_os = "windows", feature = "windows_desktop"))]
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

#[cfg(all(target_os = "windows", feature = "windows_desktop"))]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        // SAFETY: `SingleInstanceGuard` 生成時に取得した有効な Mutex ハンドルを Drop 時に1度だけ解放する。
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

/// 指定された名前の Named Mutex を取得し、二重起動を防止します。
///
/// 既に起動している場合は `None` を返し、新規起動の場合は `SingleInstanceGuard` を返します。
/// 返されたガードは、アプリ起動中保持し続ける必要があります。
#[cfg(all(target_os = "windows", feature = "windows_desktop"))]
pub fn acquire_single_instance(mutex_name: &str) -> Option<SingleInstanceGuard> {
    use windows::core::HSTRING;
    let name = HSTRING::from(mutex_name);

    // SAFETY: Win32 `CreateMutexW` に有効な `HSTRING` を渡し、無効ハンドル・重複起動時は解放して `None` を返す。
    unsafe {
        match CreateMutexW(None, true, &name) {
            Ok(handle) if !handle.is_invalid() => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    let _ = CloseHandle(handle);
                    None
                } else {
                    Some(SingleInstanceGuard { handle })
                }
            }
            _ => None,
        }
    }
}

/// 単一インスタンスを保証するためのガード構造体 (非Windows環境またはダミー実装用)。
#[cfg(not(all(target_os = "windows", feature = "windows_desktop")))]
pub struct SingleInstanceGuard;

/// 指定された名前の Named Mutex を取得し、二重起動を防止します (非Windows環境またはダミー実装用)。
///
/// Windows 以外のプラットフォームでは、常に `Some(SingleInstanceGuard)` を返します。
#[cfg(not(all(target_os = "windows", feature = "windows_desktop")))]
pub fn acquire_single_instance(_mutex_name: &str) -> Option<SingleInstanceGuard> {
    Some(SingleInstanceGuard)
}

/// 指定された名前の Named Mutex の取得を指定回数までリトライしながら試行します。
///
/// 自己更新による即時再起動時など、旧プロセスの終了直後に新プロセスが起動する場面で
/// わずかなタイミング差による二重起動誤検知を回避するために使用します。
pub fn acquire_single_instance_with_retry(
    mutex_name: &str,
    max_attempts: usize,
    retry_interval: std::time::Duration,
) -> Option<SingleInstanceGuard> {
    let attempts = max_attempts.max(1);
    for attempt in 0..attempts {
        if let Some(guard) = acquire_single_instance(mutex_name) {
            return Some(guard);
        }
        if attempt + 1 < attempts {
            std::thread::sleep(retry_interval);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_acquire_single_instance() {
        {
            let guard1 = acquire_single_instance("common_lib_test_mutex");
            assert!(guard1.is_some());

            let guard2 = acquire_single_instance("common_lib_test_mutex");
            #[cfg(all(target_os = "windows", feature = "windows_desktop"))]
            {
                assert!(guard2.is_none());
            }
            #[cfg(not(all(target_os = "windows", feature = "windows_desktop")))]
            {
                assert!(guard2.is_some());
            }
        }

        let guard3 = acquire_single_instance("common_lib_test_mutex");
        assert!(guard3.is_some());
    }

    #[test]
    fn test_acquire_single_instance_with_retry() {
        let guard = acquire_single_instance_with_retry(
            "common_lib_test_retry_mutex",
            3,
            std::time::Duration::from_millis(10),
        );
        assert!(guard.is_some());
    }

    #[test]
    fn test_check_single_instance() {
        let mutex_name = "common_lib_test_check_mutex";
        let res1 = check_single_instance(mutex_name, "test_app");
        assert!(res1.is_ok());

        #[cfg(target_os = "windows")]
        {
            let res2 = check_single_instance(mutex_name, "test_app");
            assert!(res2.is_err());
            if let Err(crate::Error::AlreadyRunning(name)) = res2 {
                assert_eq!(name, "test_app");
            } else {
                panic!("Expected AlreadyRunning error");
            }
        }
    }
}
