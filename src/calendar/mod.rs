//! # calendar
//!
//! カレンダー・日付計算に関する共通ユーティリティを提供します。
//!
//! ## 提供サブモジュール
//! - [`jp_holidays`] - 日本の祝日算出エンジン（固定祝日、ハッピーマンデー、歴代天皇誕生日、天文計算による春分・秋分、振替休日、国民の休日、特例上書き）

pub mod jp_holidays;

pub use jp_holidays::{
    DEFAULT_JP_HOLIDAYS_JSON, EmperorBirthdayRule, HappyMondayRule, HolidayConfig,
    LegacyHappyMondayRule, calculate_holidays, day_of_week, days_in_month, get_nth_monday,
    is_leap_year, validate_and_parse_config,
};
