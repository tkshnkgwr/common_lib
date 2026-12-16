//! GUI ウィンドウ状態の自動記憶・復元およびマルチモニタ安全ガードモジュール。
//!
//! アプリ終了時のウィンドウ座標・サイズ・最大化フラグを JSON ファイルへ永続化し、
//! 次回起動時に画面外脱出防止（マルチモニタ切断・解像度変更時の自動フォールバック）付きで復元します。

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 既定の最小許容ウィンドウ幅 (px)
pub const DEFAULT_MIN_WINDOW_WIDTH: f32 = 640.0;
/// 既定の最小許容ウィンドウ高さ (px)
pub const DEFAULT_MIN_WINDOW_HEIGHT: f32 = 480.0;
/// 既定の初期ウィンドウ幅 (px)
pub const DEFAULT_WINDOW_WIDTH: f32 = 1024.0;
/// 既定の初期ウィンドウ高さ (px)
pub const DEFAULT_WINDOW_HEIGHT: f32 = 768.0;
/// 既定の最小画面内残存面積比（0.20 = 80%以上はみ出したら中央配置へフォールバック）
pub const DEFAULT_MIN_VISIBLE_RATIO: f32 = 0.20;

fn default_x() -> f32 {
    100.0
}
fn default_y() -> f32 {
    100.0
}
fn default_width() -> f32 {
    DEFAULT_WINDOW_WIDTH
}
fn default_height() -> f32 {
    DEFAULT_WINDOW_HEIGHT
}

/// ウィンドウサイズの最小制約・既定値・画面内残存率の設定。
///
/// # Examples
///
/// ```
/// use common_lib::desktop::window_state::WindowConstraints;
///
/// let compact = WindowConstraints {
///     min_width: 320.0,
///     min_height: 240.0,
///     default_width: 480.0,
///     default_height: 360.0,
///     min_visible_ratio: 0.25,
/// };
/// assert_eq!(compact.min_width, 320.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowConstraints {
    /// 最小許容ウィンドウ幅 (px)
    pub min_width: f32,
    /// 最小許容ウィンドウ高さ (px)
    pub min_height: f32,
    /// 不正値時のフォールバック幅 (px)
    pub default_width: f32,
    /// 不正値時のフォールバック高さ (px)
    pub default_height: f32,
    /// 画面内に残っているべき最小面積比（`0.0..=1.0`）
    pub min_visible_ratio: f32,
}

impl Default for WindowConstraints {
    fn default() -> Self {
        Self {
            min_width: DEFAULT_MIN_WINDOW_WIDTH,
            min_height: DEFAULT_MIN_WINDOW_HEIGHT,
            default_width: DEFAULT_WINDOW_WIDTH,
            default_height: DEFAULT_WINDOW_HEIGHT,
            min_visible_ratio: DEFAULT_MIN_VISIBLE_RATIO,
        }
    }
}

/// 矩形領域（画面領域・交差判定・安全ガード計算用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectBounds {
    /// 左上 X 座標 (px)
    pub min_x: f32,
    /// 左上 Y 座標 (px)
    pub min_y: f32,
    /// 幅 (px)
    pub width: f32,
    /// 高さ (px)
    pub height: f32,
}

impl RectBounds {
    /// 座標とサイズから [`RectBounds`] を生成します。
    pub fn new(min_x: f32, min_y: f32, width: f32, height: f32) -> Self {
        Self {
            min_x,
            min_y,
            width,
            height,
        }
    }

    /// 右端 X 座標 (`min_x + width`) を返します。
    pub fn max_x(&self) -> f32 {
        self.min_x + self.width
    }

    /// 下端 Y 座標 (`min_y + height`) を返します。
    pub fn max_y(&self) -> f32 {
        self.min_y + self.height
    }

    /// 矩形面積（幅または高さが 0 以下の場合は 0.0）を返します。
    pub fn area(&self) -> f32 {
        if self.width > 0.0 && self.height > 0.0 {
            self.width * self.height
        } else {
            0.0
        }
    }

    /// 2 つの矩形の交差（重複）領域を算出します。
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let left = self.min_x.max(other.min_x);
        let top = self.min_y.max(other.min_y);
        let right = self.max_x().min(other.max_x());
        let bottom = self.max_y().min(other.max_y());

        if right > left && bottom > top {
            Some(Self {
                min_x: left,
                min_y: top,
                width: right - left,
                height: bottom - top,
            })
        } else {
            None
        }
    }
}

/// ウィンドウ表示状態データ。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowState {
    /// デスクトップ上の表示開始 X 座標 (px)
    #[serde(default = "default_x")]
    pub x: f32,
    /// デスクトップ上の表示開始 Y 座標 (px)
    #[serde(default = "default_y")]
    pub y: f32,
    /// 通常表示時のウィンドウ幅 (px)
    #[serde(default = "default_width")]
    pub width: f32,
    /// 通常表示時のウィンドウ高さ (px)
    #[serde(default = "default_height")]
    pub height: f32,
    /// 前回終了時にウィンドウが最大化されていたか
    #[serde(default)]
    pub is_maximized: bool,
    /// 座標指定が有効か（`false` の場合は OS・フレームワークの中央配置へフォールバック）
    #[serde(skip)]
    pub custom_position: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            x: default_x(),
            y: default_y(),
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            is_maximized: false,
            custom_position: false,
        }
    }
}

impl WindowState {
    /// 既定制約（[`WindowConstraints::default`]）を用いて座標付きのウィンドウ状態を作成します。
    pub fn with_pos(x: f32, y: f32, width: f32, height: f32, is_maximized: bool) -> Self {
        Self::with_pos_constrained(
            x,
            y,
            width,
            height,
            is_maximized,
            &WindowConstraints::default(),
        )
    }

    /// 指定した制約に基づいて座標付きのウィンドウ状態を作成します。
    pub fn with_pos_constrained(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        is_maximized: bool,
        constraints: &WindowConstraints,
    ) -> Self {
        let mut state = Self {
            x,
            y,
            width: width.max(constraints.min_width),
            height: height.max(constraints.min_height),
            is_maximized,
            custom_position: true,
        };
        state.sanitize_size(constraints);
        state
    }

    /// サイズ・座標の最小値および有限値健全性を保証します。
    pub fn sanitize_size(&mut self, constraints: &WindowConstraints) {
        if self.width < constraints.min_width || !self.width.is_finite() {
            self.width = constraints.default_width;
        }
        if self.height < constraints.min_height || !self.height.is_finite() {
            self.height = constraints.default_height;
        }
        if !self.x.is_finite() || !self.y.is_finite() {
            self.x = 0.0;
            self.y = 0.0;
            self.custom_position = false;
        }
    }

    /// 指定されたデスクトップ領域に対して安全ガードを適用し、
    /// 完全に画面外、または残存面積比が `constraints.min_visible_ratio` 未満の場合に
    /// `custom_position = false`（中央配置フォールバック）へ切り替えます。
    pub fn apply_safety_guard(&mut self, screen: RectBounds, constraints: &WindowConstraints) {
        let had_non_finite_pos = !self.x.is_finite() || !self.y.is_finite();
        self.sanitize_size(constraints);
        if had_non_finite_pos {
            self.custom_position = false;
            return;
        }

        let win_bounds = RectBounds::new(self.x, self.y, self.width, self.height);
        let win_area = win_bounds.area();

        if !win_area.is_finite() || win_area <= 0.0 {
            self.custom_position = false;
            return;
        }

        match win_bounds.intersection(&screen) {
            Some(inter) => {
                let overlap_ratio = inter.area() / win_area;
                self.custom_position = overlap_ratio >= constraints.min_visible_ratio;
            }
            None => {
                self.custom_position = false;
            }
        }
    }

    /// 指定パスから JSON データを読み込み、サイズ健全性を検証して返します。
    ///
    /// # Errors
    /// ファイル読み込み失敗時は [`Error::Io`]、JSON パース失敗時は [`Error::Serialization`] を返します。
    pub fn load_from_file(path: &Path, constraints: &WindowConstraints) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let mut state: WindowState =
            serde_json::from_str(&content).map_err(|e| Error::Serialization(e.to_string()))?;
        state.custom_position = true;
        state.sanitize_size(constraints);
        Ok(state)
    }

    /// 指定パスから状態をロードし、現在の仮想画面領域に基づき安全ガードを適用した上で返します。
    ///
    /// ファイルが存在しない、または破損している場合は制約に基づくデフォルト状態を返します。
    pub fn load_and_validate(path: &Path, constraints: &WindowConstraints) -> Self {
        let mut state = if path.exists() {
            Self::load_from_file(path, constraints).unwrap_or_else(|_| Self {
                width: constraints.default_width,
                height: constraints.default_height,
                ..Self::default()
            })
        } else {
            Self {
                width: constraints.default_width,
                height: constraints.default_height,
                ..Self::default()
            }
        };

        let screen = get_current_screen_bounds();
        state.apply_safety_guard(screen, constraints);
        state
    }

    /// 現在の状態を JSON 形式で指定パスへ保存します（親ディレクトリは自動作成）。
    ///
    /// # Errors
    /// ディレクトリ作成・ファイル書き込み失敗時は [`Error::Io`]、JSON シリアライズ失敗時は [`Error::Serialization`] を返します。
    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let json_str =
            serde_json::to_string_pretty(self).map_err(|e| Error::Serialization(e.to_string()))?;
        std::fs::write(path, json_str)?;
        Ok(())
    }
}

/// 現在接続されているモニタ全体の仮想画面領域を取得します。
pub fn get_current_screen_bounds() -> RectBounds {
    #[cfg(windows)]
    {
        get_windows_virtual_screen_bounds()
    }
    #[cfg(not(windows))]
    {
        RectBounds::new(0.0, 0.0, 3840.0, 2160.0)
    }
}

#[cfg(windows)]
fn get_windows_virtual_screen_bounds() -> RectBounds {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetSystemMetrics(n_index: i32) -> i32;
    }

    // SAFETY: Win32 `GetSystemMetrics` はスレッドセーフな読み取り専用 API であり、
    // 整数定数（SM_*）のみを受け取るため不正なメモリ参照は発生しない。
    unsafe {
        let left = GetSystemMetrics(76) as f32; // SM_XVIRTUALSCREEN
        let top = GetSystemMetrics(77) as f32; // SM_YVIRTUALSCREEN
        let width = GetSystemMetrics(78) as f32; // SM_CXVIRTUALSCREEN
        let height = GetSystemMetrics(79) as f32; // SM_CYVIRTUALSCREEN

        if width > 0.0 && height > 0.0 {
            RectBounds::new(left, top, width, height)
        } else {
            let cx = GetSystemMetrics(0) as f32; // SM_CXSCREEN
            let cy = GetSystemMetrics(1) as f32; // SM_CYSCREEN
            let w = if cx > 0.0 { cx } else { 1920.0 };
            let h = if cy > 0.0 { cy } else { 1080.0 };
            RectBounds::new(0.0, 0.0, w, h)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_bounds_intersection() {
        let r1 = RectBounds::new(0.0, 0.0, 100.0, 100.0);
        let r2 = RectBounds::new(50.0, 50.0, 100.0, 100.0);
        let inter = r1.intersection(&r2).unwrap();
        assert_eq!(inter.min_x, 50.0);
        assert_eq!(inter.min_y, 50.0);
        assert_eq!(inter.width, 50.0);
        assert_eq!(inter.height, 50.0);
        assert_eq!(inter.area(), 2500.0);
    }

    #[test]
    fn test_safety_guard_fully_inside() {
        let screen = RectBounds::new(0.0, 0.0, 1920.0, 1080.0);
        let constraints = WindowConstraints::default();
        let mut state = WindowState::with_pos(100.0, 100.0, 1024.0, 768.0, false);
        state.apply_safety_guard(screen, &constraints);
        assert!(state.custom_position);
        assert_eq!(state.x, 100.0);
        assert_eq!(state.y, 100.0);
    }

    #[test]
    fn test_safety_guard_completely_outside() {
        let screen = RectBounds::new(0.0, 0.0, 1920.0, 1080.0);
        let constraints = WindowConstraints::default();
        let mut state = WindowState::with_pos(2500.0, 100.0, 1024.0, 768.0, false);
        state.apply_safety_guard(screen, &constraints);
        assert!(!state.custom_position, "完全画面外はフォールバックすること");
    }

    #[test]
    fn test_safety_guard_over_80_percent_outside() {
        let screen = RectBounds::new(0.0, 0.0, 1000.0, 1000.0);
        let constraints = WindowConstraints::default();
        let mut state = WindowState::with_pos(900.0, 100.0, 1000.0, 500.0, false);
        state.apply_safety_guard(screen, &constraints);
        assert!(
            !state.custom_position,
            "80%以上はみ出した場合はフォールバックすること"
        );
    }

    #[test]
    fn test_safety_guard_under_80_percent_outside() {
        let screen = RectBounds::new(0.0, 0.0, 1000.0, 1000.0);
        let constraints = WindowConstraints::default();
        let mut state = WindowState::with_pos(700.0, 100.0, 1000.0, 500.0, false);
        state.apply_safety_guard(screen, &constraints);
        assert!(
            state.custom_position,
            "画面内に20%以上残っていれば有効とみなすこと"
        );
    }

    #[test]
    fn test_json_serialization_roundtrip() {
        let temp = tempfile::tempdir().expect("tempdir 作成成功");
        let path = temp.path().join("window_state.json");
        let constraints = WindowConstraints::default();

        let original = WindowState::with_pos(150.0, 200.0, 1280.0, 800.0, true);
        original.save_to_file(&path).expect("保存成功");

        let loaded = WindowState::load_from_file(&path, &constraints).expect("読み込み成功");
        assert_eq!(loaded.x, 150.0);
        assert_eq!(loaded.y, 200.0);
        assert_eq!(loaded.width, 1280.0);
        assert_eq!(loaded.height, 800.0);
        assert!(loaded.is_maximized);
    }
}
