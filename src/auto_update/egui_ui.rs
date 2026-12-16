//! # egui 向けタイトルバー自動更新 UI ＆ コントローラ (`auto_update::egui_ui`)
//!
//! [`UpdateManager`] をラップし、バックグラウンドでの更新確認・ワンクリックでのダウンロード＆
//! 稼働中バイナリの安全置換（脱皮スワップ）・タイトルバー上のピル型バッジ表示と
//! 再起動トリガーを `egui` アプリへ数行で組み込めるようにします。

use super::{
    AssetInfo, MoultError, ReleaseInfo, UpdateCheckResult, UpdateConfig, UpdateManager,
    UpdateStatus, check_install_dir_writable, cleanup_old_binaries_with_log,
    cleanup_staging_dir_at,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// タイトルバーの更新バッジ操作からアプリ本体へ返されるアクション。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlebarUpdateAction {
    /// 追加アクション不要
    None,
    /// 新バージョンへの置換が完了し、ユーザーが「再起動」をクリックした
    RestartRequested,
}

/// タイトルバー更新バッジの配色設定（アプリのテーマパレットに合わせて調整可能）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateBadgeColors {
    /// 新版通知・進行中のアクセント文字色
    pub accent: egui::Color32,
    /// 通常ピルの背景色
    pub pill_bg: egui::Color32,
    /// 通常ピルの枠線色
    pub border: egui::Color32,
    /// 控えめな通知テキスト色
    pub text_muted: egui::Color32,
}

impl Default for UpdateBadgeColors {
    fn default() -> Self {
        Self {
            accent: egui::Color32::from_rgb(59, 130, 246),
            pill_bg: egui::Color32::from_rgba_unmultiplied(30, 41, 59, 180),
            border: egui::Color32::from_rgba_unmultiplied(148, 163, 184, 90),
            text_muted: egui::Color32::from_rgb(148, 163, 184),
        }
    }
}

/// 検知済みの新バージョン情報（enum サイズ肥大化を防ぐため Box 化して保持）。
#[derive(Debug, Clone)]
pub struct AvailableUpdate {
    /// 最新リリースのメタデータ
    pub release: ReleaseInfo,
    /// ダウンロード対象の実行パッケージアセット
    pub target_asset: AssetInfo,
    /// 添付されている SHA-256 チェックサムアセット
    pub sha256_asset: Option<AssetInfo>,
}

/// タイトルバーに表示する自動更新 UI の状態。
#[derive(Debug, Clone)]
pub enum UpdateUiState {
    /// 非表示（待機中・最新確認済み）
    Hidden,
    /// 更新確認中（`manual == true` のときのみタイトルバーに表示）
    Checking {
        /// ユーザー操作による手動確認かどうか
        manual: bool,
    },
    /// 手動確認で最新版だった場合の一時通知
    UpToDateNotice {
        /// 自動非表示になる時刻
        expires_at: Instant,
    },
    /// 新バージョンを検知済み（クリックでダウンロード＆インストール開始）
    Available(Box<AvailableUpdate>),
    /// ダウンロードおよびバイナリ置換を実行中
    Installing {
        /// インストール中のバージョン文字列
        version: String,
    },
    /// バイナリ置換完了（クリックで最新版へ再起動）
    ReadyToRestart {
        /// 適用完了したバージョン文字列
        version: String,
    },
    /// 更新処理エラー（ホバーで詳細、クリックで閉じる）
    Error {
        /// ユーザー向けエラーメッセージ
        message: String,
    },
}

/// `egui` アプリケーション向けの汎用自動更新コントローラ。
pub struct EguiAutoUpdater {
    manager: Arc<UpdateManager>,
    ui_state: Arc<Mutex<UpdateUiState>>,
    log_path: Option<PathBuf>,
}

impl EguiAutoUpdater {
    /// 指定された [`UpdateConfig`] から自動更新コントローラを生成します。
    pub fn new(config: UpdateConfig) -> Self {
        let log_path = config.log_path.clone();
        Self {
            manager: Arc::new(UpdateManager::new(config)),
            ui_state: Arc::new(Mutex::new(UpdateUiState::Hidden)),
            log_path,
        }
    }

    /// 現在の UI 状態のスナップショットを取得します。
    pub fn ui_state(&self) -> UpdateUiState {
        self.ui_state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// 起動時に前回アップデートで残った `.old` バイナリをバックグラウンドで清掃します。
    pub fn cleanup_old_binaries_on_startup(&self) {
        let log_path = self.log_path.clone();
        std::thread::spawn(move || {
            cleanup_old_binaries_with_log(log_path.as_deref());
        });
    }

    /// バックグラウンドスレッドで GitHub Releases の最新バージョンを確認します。
    ///
    /// `manual == false`（起動時自動確認）の場合は、最新時やオフラインエラー時に
    /// タイトルバーへ不要な通知を出さず静かに完了します。
    pub fn check_in_background(&self, ctx: egui::Context, manual: bool) {
        {
            let mut state = self.ui_state.lock().unwrap_or_else(|e| e.into_inner());
            match *state {
                UpdateUiState::Checking { .. }
                | UpdateUiState::Installing { .. }
                | UpdateUiState::ReadyToRestart { .. } => return,
                _ => {
                    *state = UpdateUiState::Checking { manual };
                }
            }
        }
        ctx.request_repaint();

        let manager = Arc::clone(&self.manager);
        let ui_state = Arc::clone(&self.ui_state);

        std::thread::spawn(move || {
            let next_state = match manager.check(manual) {
                Ok(UpdateCheckResult::UpdateAvailable {
                    latest_release,
                    target_asset,
                    sha256_asset,
                    ..
                }) => UpdateUiState::Available(Box::new(AvailableUpdate {
                    release: *latest_release,
                    target_asset,
                    sha256_asset,
                })),
                Ok(UpdateCheckResult::UpToDate { .. }) => {
                    if manual {
                        UpdateUiState::UpToDateNotice {
                            expires_at: Instant::now() + Duration::from_secs(4),
                        }
                    } else {
                        UpdateUiState::Hidden
                    }
                }
                Err(e) => {
                    if manual {
                        UpdateUiState::Error {
                            message: format_user_error(&e),
                        }
                    } else {
                        UpdateUiState::Hidden
                    }
                }
            };

            *ui_state.lock().unwrap_or_else(|e| e.into_inner()) = next_state;
            ctx.request_repaint();
        });
    }

    /// 検知済みの新バージョンをダウンロードし、稼働中バイナリの置換までバックグラウンドで完了させます。
    pub fn start_download_and_install(&self, ctx: egui::Context) {
        let available = {
            let mut state = self.ui_state.lock().unwrap_or_else(|e| e.into_inner());
            match state.clone() {
                UpdateUiState::Available(info) => {
                    let version = info.release.version.clone();
                    *state = UpdateUiState::Installing { version };
                    info
                }
                _ => return,
            }
        };
        let AvailableUpdate {
            release,
            target_asset,
            sha256_asset,
        } = *available;
        ctx.request_repaint();

        let manager = Arc::clone(&self.manager);
        let ui_state = Arc::clone(&self.ui_state);

        std::thread::spawn(move || {
            let result = (|| -> Result<String, MoultError> {
                check_install_dir_writable()?;
                let staging_dir =
                    manager.download(&release, &target_asset, sha256_asset.as_ref(), None)?;
                let apply_res = manager.apply(&staging_dir);
                cleanup_staging_dir_at(&staging_dir);
                apply_res?;
                Ok(release.version.clone())
            })();

            let next_state = match result {
                Ok(version) => UpdateUiState::ReadyToRestart { version },
                Err(e) => UpdateUiState::Error {
                    message: format_user_error(&e),
                },
            };

            *ui_state.lock().unwrap_or_else(|e| e.into_inner()) = next_state;
            ctx.request_repaint();
        });
    }

    /// タイトルバーに更新状態に応じたピル型ボタンを描画します。
    pub fn render_titlebar_badge(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        colors: UpdateBadgeColors,
    ) -> TitlebarUpdateAction {
        let current = self.ui_state();

        match current {
            UpdateUiState::Hidden | UpdateUiState::Checking { manual: false } => {
                TitlebarUpdateAction::None
            }
            UpdateUiState::Checking { manual: true } => {
                render_status_pill(
                    ui,
                    "更新を確認中...",
                    colors.pill_bg,
                    colors.border,
                    colors.text_muted,
                );
                ctx.request_repaint_after(Duration::from_millis(250));
                TitlebarUpdateAction::None
            }
            UpdateUiState::UpToDateNotice { expires_at } => {
                let now = Instant::now();
                if now >= expires_at {
                    *self.ui_state.lock().unwrap_or_else(|e| e.into_inner()) =
                        UpdateUiState::Hidden;
                    return TitlebarUpdateAction::None;
                }
                ctx.request_repaint_after(expires_at.saturating_duration_since(now));
                let resp = render_action_pill(
                    ui,
                    "最新バージョンです",
                    colors.pill_bg,
                    colors.border,
                    colors.text_muted,
                );
                if resp.on_hover_text("クリックして閉じる").clicked() {
                    *self.ui_state.lock().unwrap_or_else(|e| e.into_inner()) =
                        UpdateUiState::Hidden;
                }
                TitlebarUpdateAction::None
            }
            UpdateUiState::Available(info) => {
                let release = &info.release;
                let label = format!("最新バージョンがあります (v{})", release.version);
                let fill = egui::Color32::from_rgba_unmultiplied(59, 130, 246, 36);
                let stroke = egui::Color32::from_rgba_unmultiplied(59, 130, 246, 150);
                let resp = render_action_pill(ui, &label, fill, stroke, colors.accent);
                if resp
                    .on_hover_text(format!(
                        "クリックして v{} をダウンロード＆インストールします",
                        release.version
                    ))
                    .clicked()
                {
                    self.start_download_and_install(ctx.clone());
                }
                TitlebarUpdateAction::None
            }
            UpdateUiState::Installing { version } => {
                let label = format_installing_label(&self.manager.status());
                let fill = egui::Color32::from_rgba_unmultiplied(59, 130, 246, 24);
                let stroke = egui::Color32::from_rgba_unmultiplied(59, 130, 246, 110);
                let resp = render_status_pill(ui, &label, fill, stroke, colors.accent);
                resp.on_hover_text(format!("v{} をダウンロード＆インストール中...", version));
                ctx.request_repaint_after(Duration::from_millis(120));
                TitlebarUpdateAction::None
            }
            UpdateUiState::ReadyToRestart { version } => {
                let fill = egui::Color32::from_rgb(16, 185, 129);
                let stroke = egui::Color32::from_rgb(5, 150, 105);
                let resp = render_action_pill(ui, "再起動", fill, stroke, egui::Color32::WHITE);
                if resp
                    .on_hover_text(format!(
                        "v{} のインストールが完了しました。クリックして再起動します",
                        version
                    ))
                    .clicked()
                {
                    return TitlebarUpdateAction::RestartRequested;
                }
                TitlebarUpdateAction::None
            }
            UpdateUiState::Error { message } => {
                let fill = egui::Color32::from_rgba_unmultiplied(239, 68, 68, 32);
                let stroke = egui::Color32::from_rgba_unmultiplied(239, 68, 68, 150);
                let text_color = egui::Color32::from_rgb(248, 113, 113);
                let resp = render_action_pill(ui, "更新エラー", fill, stroke, text_color);
                if resp
                    .on_hover_text(format!("{message}\n（クリックして閉じる）"))
                    .clicked()
                {
                    *self.ui_state.lock().unwrap_or_else(|e| e.into_inner()) =
                        UpdateUiState::Hidden;
                }
                TitlebarUpdateAction::None
            }
        }
    }
}

fn render_action_pill(
    ui: &mut egui::Ui,
    label: &str,
    fill: egui::Color32,
    stroke: egui::Color32,
    text_color: egui::Color32,
) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).size(11.0).color(text_color))
            .fill(fill)
            .stroke(egui::Stroke::new(1.0, stroke))
            .corner_radius(egui::CornerRadius::same(11))
            .min_size(egui::vec2(0.0, 22.0)),
    )
}

fn render_status_pill(
    ui: &mut egui::Ui,
    label: &str,
    fill: egui::Color32,
    stroke: egui::Color32,
    text_color: egui::Color32,
) -> egui::Response {
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(11.0).color(text_color))
        })
        .response
}

/// ダウンロード・インストール進捗に応じたラベル文字列を生成します。
pub fn format_installing_label(status: &UpdateStatus) -> String {
    match status {
        UpdateStatus::Downloading {
            downloaded,
            total: Some(total),
        } if *total > 0 => {
            let pct = ((*downloaded as f64 / *total as f64) * 100.0).clamp(0.0, 100.0) as u32;
            format!("更新中... {pct}%")
        }
        UpdateStatus::Downloading { .. } => "更新中...".to_string(),
        UpdateStatus::ReadyToApply { .. } => "インストール中...".to_string(),
        _ => "更新中...".to_string(),
    }
}

/// エラー型をユーザー向けの分かりやすい日本語メッセージへ変換します。
pub fn format_user_error(err: &MoultError) -> String {
    match err {
        MoultError::PermissionDenied(dir) => format!(
            "インストール先 ({dir}) への書き込み権限がありません。インストーラーまたは管理者権限で更新してください。"
        ),
        MoultError::Network(_) => {
            "更新サーバーへ接続できませんでした。ネットワーク接続を確認してください。".to_string()
        }
        MoultError::ChecksumMismatch { .. } => {
            "ダウンロードファイルの整合性検証 (SHA-256) に失敗しました。".to_string()
        }
        MoultError::ChecksumMissing(_) => {
            "リリースに SHA-256 チェックサムが添付されていないため更新を中止しました。".to_string()
        }
        MoultError::AssetNotFound { .. } => {
            "この環境向けの更新パッケージがリリース内に見つかりませんでした。".to_string()
        }
        other => format!("更新処理に失敗しました: {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_installing_label_progress() {
        assert_eq!(
            format_installing_label(&UpdateStatus::Downloading {
                downloaded: 50,
                total: Some(100),
            }),
            "更新中... 50%"
        );
        assert_eq!(
            format_installing_label(&UpdateStatus::Downloading {
                downloaded: 1024,
                total: None,
            }),
            "更新中..."
        );
        assert_eq!(format_installing_label(&UpdateStatus::Idle), "更新中...");
    }

    #[test]
    fn test_format_user_error_messages() {
        let perm = format_user_error(&MoultError::PermissionDenied(
            "C:\\Program Files\\App".to_string(),
        ));
        assert!(perm.contains("書き込み権限がありません"));

        let net = format_user_error(&MoultError::Network("timeout".to_string()));
        assert!(net.contains("ネットワーク接続"));
    }
}
