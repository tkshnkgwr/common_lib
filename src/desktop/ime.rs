//! OS（Windows）の IME ON/OFF 状態を取得・制御する軽量モジュール。
//!
//! モード遷移やショートカット入力時に IME を自動 OFF にして日本語入力の誤爆を防いだり、
//! 入力モード復帰時に前回の IME 状態を復元したりする用途で利用できます。
//! Windows 以外のプラットフォームでは安全なスタブとして動作します。

/// 現在の自プロセスフォアグラウンドウィンドウにおける IME の ON/OFF 状態を取得します。
///
/// Windows 以外の環境、または自プロセス以外のウィンドウがフォアグラウンドの場合は `None` を返します。
#[cfg(target_os = "windows")]
pub fn get_ime_open_status() -> Option<bool> {
    // SAFETY: Win32 の標準 API (`user32`, `imm32`, `kernel32`) を呼び出し、
    // 自プロセス所有の HWND に対して取得した HIMC を必ず `ImmReleaseContext` で解放する。
    unsafe {
        let hwnd = current_process_foreground_hwnd()?;
        let himc = ImmGetContext(hwnd);
        if himc.is_null() {
            return None;
        }
        let open = ImmGetOpenStatus(himc) != 0;
        let _ = ImmReleaseContext(hwnd, himc);
        Some(open)
    }
}

/// 現在の自プロセスフォアグラウンドウィンドウにおける IME の ON/OFF 状態を設定します。
///
/// `open` に `true` を渡すと IME を ON、`false` を渡すと IME を OFF に切り替えます。
/// 設定できた場合は `true`、Windows 以外の環境や IME コンテキスト未取得の場合は `false` を返します。
#[cfg(target_os = "windows")]
pub fn set_ime_open_status(open: bool) -> bool {
    // SAFETY: Win32 の標準 API (`user32`, `imm32`, `kernel32`) を呼び出し、
    // 自プロセス所有の HWND に対して取得した HIMC を必ず `ImmReleaseContext` で解放する。
    unsafe {
        let Some(hwnd) = current_process_foreground_hwnd() else {
            return false;
        };
        let himc = ImmGetContext(hwnd);
        if himc.is_null() {
            return false;
        }
        let ok = ImmSetOpenStatus(himc, i32::from(open)) != 0;
        let _ = ImmReleaseContext(hwnd, himc);
        ok
    }
}

/// 現在の自プロセスフォアグラウンドウィンドウにおける IME の ON/OFF 状態を取得します（非 Windows スタブ）。
///
/// 非 Windows 環境では OS IME 制御を行わないため常に `None` を返します。
#[cfg(not(target_os = "windows"))]
pub fn get_ime_open_status() -> Option<bool> {
    None
}

/// 現在の自プロセスフォアグラウンドウィンドウにおける IME の ON/OFF 状態を設定します（非 Windows スタブ）。
///
/// 非 Windows 環境では OS IME 制御を行わないため常に `false` を返します。
#[cfg(not(target_os = "windows"))]
pub fn set_ime_open_status(_open: bool) -> bool {
    false
}

/// 現在のフォアグラウンドウィンドウが自プロセス所有である場合に、その `HWND` を返します。
///
/// フォアグラウンドウィンドウが存在しない場合や他プロセス所有の場合は `None` を返します。
#[cfg(target_os = "windows")]
unsafe fn current_process_foreground_hwnd() -> Option<*mut core::ffi::c_void> {
    // SAFETY: 引数なしでフォアグラウンド HWND を取得し、プロセス ID が自プロセスと一致する場合のみ返す。
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != GetCurrentProcessId() {
            return None;
        }
        Some(hwnd)
    }
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut core::ffi::c_void;
    fn GetWindowThreadProcessId(hwnd: *mut core::ffi::c_void, process_id: *mut u32) -> u32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessId() -> u32;
}

#[cfg(target_os = "windows")]
#[link(name = "imm32")]
unsafe extern "system" {
    fn ImmGetContext(hwnd: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn ImmGetOpenStatus(himc: *mut core::ffi::c_void) -> i32;
    fn ImmSetOpenStatus(himc: *mut core::ffi::c_void, open: i32) -> i32;
    fn ImmReleaseContext(hwnd: *mut core::ffi::c_void, himc: *mut core::ffi::c_void) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ime_calls_do_not_panic() {
        // ヘッドレス環境・テストランナー下でも安全に呼び出せることを検証
        let status = get_ime_open_status();
        if let Some(current) = status {
            let _ = set_ime_open_status(current);
        }
    }
}
