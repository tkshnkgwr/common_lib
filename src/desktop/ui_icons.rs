//! UI 用の単色線画ベクターアイコン描画モジュール。
//!
//! 外部画像や SVG 依存を追加せず、`egui::Painter` の基本図形プリミティブだけで
//! OS・フォント非依存かつ高 DPI 環境でもくっきり描画される単色アウトラインアイコン群
//! （全 85 種およびアイコン付き見出し・ボタン・選択可能トグル部品）を提供します。
//!
//! `egui` feature を有効化した場合に利用できます。

use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

/// 汎用単色線画アイコン種別（全 85 バリアント）。
///
/// 将来バリアントを追加しても既存アプリ側の `match` を破壊しないよう `#[non_exhaustive]` を付与しています。
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiIcon {
    // --- ファイル・ツリー・検索 ---
    /// フォルダ輪郭（閉じたフォルダ）
    Folder,
    /// 開いたフォルダ輪郭
    FolderOpen,
    /// 文書（ファイル）
    FileText,
    /// 新規文書作成（文書＋右下プラス）
    FilePlus,
    /// 虫眼鏡（検索）
    Search,
    /// 虫眼鏡＋プラス（拡大）
    ZoomIn,
    /// 虫眼鏡＋マイナス（縮小）
    ZoomOut,
    /// 階層ライン 3 段（アウトライン）
    Outline,
    /// 漏斗（絞り込み・フィルター）
    Filter,
    /// 上下矢印（並び替え・ソート）
    Sort,

    // --- レイアウト・ウィンドウ ---
    /// 左ペイン枠（サイドバートグル、`active` 時は左ペインを薄塗り）
    Sidebar {
        /// ペインが開いている（強調表示する）かどうか
        active: bool,
    },
    /// 右帯枠（ミニマップトグル、`active` 時は右帯を薄塗り）
    Minimap {
        /// ペインが開いている（強調表示する）かどうか
        active: bool,
    },
    /// 四隅コーナー（最大化・原寸表示）
    Maximize,
    /// 水平バー（最小化）
    Minimize,
    /// 画鋲（最前面固定・ピン留め）
    Pin,
    /// 上下向き内側シェブロン＋中央線（全て折りたたむ）
    CollapseAll,

    // --- ナビゲーション・矢印 ---
    /// 上向き矢印
    ArrowUp,
    /// 下向き矢印
    ArrowDown,
    /// 左向き矢印
    ArrowLeft,
    /// 右向き矢印
    ArrowRight,
    /// 上向きシェブロン
    ChevronUp,
    /// 下向きシェブロン
    ChevronDown,
    /// 左向きシェブロン
    ChevronLeft,
    /// 右向きシェブロン
    ChevronRight,
    /// 左右対向矢印（左右入替）
    SwapHorizontal,
    /// 家（ホーム）
    Home,
    /// 横 3 本線（メニュー）
    Menu,
    /// 横 3 点リーダー（その他メニュー）
    MoreHorizontal,
    /// 縦 3 点リーダー（その他メニュー）
    MoreVertical,
    /// 角丸枠＋右上矢印（外部リンク・別タブで開く）
    ExternalLink,

    // --- 編集・操作・転送 ---
    /// 斜め鉛筆（編集）
    Pencil,
    /// 重なる 2 枚の文書（コピー）
    Copy,
    /// ハサミ（切り取り）
    Scissors,
    /// クリップボード（貼り付け）
    Clipboard,
    /// 枠＋内部ライン（すべて選択）
    SelectAll,
    /// フロッピーディスク（保存）
    Save,
    /// ゴミ箱（削除）
    Trash,
    /// プラス（追加）
    Plus,
    /// マイナス（削除・アンステージング）
    Minus,
    /// ×印（閉じる・キャンセル）
    Close,
    /// 左向きUターン矢印（元に戻す）
    Undo,
    /// 右向きUターン矢印（やり直す）
    Redo,
    /// 下向き矢印＋トレイ（ダウンロード）
    Download,
    /// 上向き矢印＋トレイ（アップロード）
    Upload,
    /// 円弧＋矢印（更新確認・リセット）
    Refresh,
    /// 上下 2 本のループ矢印（同期・再読込）
    Sync,
    /// プリンタ（印刷）
    Printer,

    // --- ステータス・通知・ヘルプ ---
    /// 単体チェックマーク
    Check,
    /// 丸チェック（成功・準備完了）
    CheckCircle,
    /// 丸×印（失敗・エラー）
    XCircle,
    /// 丸 `i`（情報）
    Info,
    /// 丸 `?`（ヘルプ）
    HelpCircle,
    /// 三角ビックリ（警告・注意）
    AlertTriangle,
    /// 鈴（通知）
    Bell,
    /// 電球（操作ヒント・ガイド）
    Lightbulb,
    /// 十字星・キラキラ（準備完了・ハイライト）
    Sparkles,

    // --- 設定・表示・テーマ ---
    /// 歯車（一般設定）
    Gear,
    /// 水平スライダー 3 本（表示・外観設定）
    Sliders,
    /// スパナ（ツール設定）
    Wrench,
    /// キーボード枠＋キー配列（キーマップ設定）
    Keyboard,
    /// 目の輪郭＋瞳（表示・不可視文字）
    Eye,
    /// 斜線付きの目（非表示・マスク）
    EyeOff,
    /// 太陽（ライトテーマ）
    Sun,
    /// 三日月（ダークテーマ）
    Moon,
    /// 鍵閉じ（読み込み専用）
    Lock,
    /// 鍵開き（編集許可）
    Unlock,
    /// イナズマ（適用・即時反映）
    Zap,

    // --- メディア・タイマー ---
    /// 右向き三角（再生）
    Play,
    /// 縦棒 2 本（一時停止）
    Pause,
    /// 四角形（停止）
    Stop,
    /// 右向き三角＋縦棒（スキップ）
    SkipForward,
    /// スピーカー＋音波（音声 ON）
    VolumeOn,
    /// スピーカー＋×印（ミュート / OFF）
    VolumeMuted,
    /// ストップウォッチ（タイマー）
    Stopwatch,
    /// 時計（時刻・履歴）
    Clock,

    // --- 開発・ユーティリティ ---
    /// Git ブランチ（縦幹線＋分岐＋3 ノード）
    GitBranch,
    /// 簡易ノード図（ダイアグラム）
    Diagram,
    /// 箱・立方体（パッケージ・アーカイブ）
    Package,
    /// 雲アウトライン（クラウド）
    Cloud,
    /// 鎖リンク（リンク・シンボリックリンク）
    Link,
    /// ターミナル枠＋`>_`（コマンド実行）
    Terminal,
    /// カレンダー（日付・祝日）
    Calendar,
    /// 五芒星アウトライン（お気に入り）
    Star,
    /// しおりリボン（ブックマーク）
    Bookmark,
    /// 値札タグ（ラベル・分類）
    Tag,
}

/// 指定矩形内に単色線画アイコンを描画します。
///
/// 線幅は矩形サイズに応じて `1.1px〜1.8px` の範囲に自動調整され、
/// どの DPI・サイズでも視認性の高いアウトラインになります。
pub fn paint_ui_icon(painter: &egui::Painter, rect: Rect, icon: UiIcon, color: Color32) {
    let side = rect.width().min(rect.height());
    let c = rect.center();
    let s = (side * 0.085).clamp(1.1, 1.8);
    let stroke = Stroke::new(s, color);
    let r = side * 0.38;
    let p = |x: f32, y: f32| Pos2::new(c.x + x * r, c.y + y * r);

    match icon {
        UiIcon::Folder => {
            let pts = vec![
                p(-0.95, -0.55),
                p(-0.95, 0.72),
                p(0.95, 0.72),
                p(0.95, -0.30),
                p(0.05, -0.30),
                p(-0.18, -0.68),
                p(-0.82, -0.68),
                p(-0.95, -0.55),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::FolderOpen => {
            let back = vec![
                p(-0.92, 0.68),
                p(-0.92, -0.62),
                p(-0.22, -0.62),
                p(0.0, -0.30),
                p(0.76, -0.30),
                p(0.76, 0.04),
            ];
            painter.add(egui::Shape::line(back, stroke));
            let front = vec![
                p(-0.92, 0.68),
                p(-0.62, 0.04),
                p(0.96, 0.04),
                p(0.66, 0.68),
                p(-0.92, 0.68),
            ];
            painter.add(egui::Shape::line(front, stroke));
        }
        UiIcon::FileText => {
            let doc = vec![
                p(-0.64, -0.84),
                p(0.24, -0.84),
                p(0.64, -0.44),
                p(0.64, 0.84),
                p(-0.64, 0.84),
                p(-0.64, -0.84),
            ];
            painter.add(egui::Shape::line(doc, stroke));
            painter.line_segment([p(0.24, -0.84), p(0.24, -0.44)], stroke);
            painter.line_segment([p(0.24, -0.44), p(0.64, -0.44)], stroke);
            painter.line_segment([p(-0.34, 0.04), p(0.34, 0.04)], stroke);
            painter.line_segment([p(-0.34, 0.40), p(0.34, 0.40)], stroke);
        }
        UiIcon::FilePlus => {
            let doc = vec![
                p(-0.64, -0.84),
                p(0.24, -0.84),
                p(0.64, -0.44),
                p(0.64, 0.84),
                p(-0.64, 0.84),
                p(-0.64, -0.84),
            ];
            painter.add(egui::Shape::line(doc, stroke));
            painter.line_segment([p(0.24, -0.84), p(0.24, -0.44)], stroke);
            painter.line_segment([p(0.24, -0.44), p(0.64, -0.44)], stroke);
            painter.line_segment([p(0.0, -0.06), p(0.0, 0.54)], stroke);
            painter.line_segment([p(-0.30, 0.24), p(0.30, 0.24)], stroke);
        }
        UiIcon::Search => {
            painter.circle_stroke(p(-0.18, -0.18), r * 0.56, stroke);
            painter.line_segment([p(0.24, 0.24), p(0.88, 0.88)], stroke);
        }
        UiIcon::ZoomIn => {
            painter.circle_stroke(p(-0.18, -0.18), r * 0.56, stroke);
            painter.line_segment([p(0.24, 0.24), p(0.88, 0.88)], stroke);
            painter.line_segment([p(-0.18, -0.44), p(-0.18, 0.08)], stroke);
            painter.line_segment([p(-0.44, -0.18), p(0.08, -0.18)], stroke);
        }
        UiIcon::ZoomOut => {
            painter.circle_stroke(p(-0.18, -0.18), r * 0.56, stroke);
            painter.line_segment([p(0.24, 0.24), p(0.88, 0.88)], stroke);
            painter.line_segment([p(-0.44, -0.18), p(0.08, -0.18)], stroke);
        }
        UiIcon::Outline => {
            painter.line_segment([p(-0.88, -0.62), p(0.88, -0.62)], stroke);
            painter.line_segment([p(-0.36, 0.0), p(0.88, 0.0)], stroke);
            painter.line_segment([p(-0.36, 0.62), p(0.88, 0.62)], stroke);
            painter.line_segment([p(-0.68, -0.62), p(-0.68, 0.62)], stroke);
        }
        UiIcon::Filter => {
            let funnel = vec![
                p(-0.84, -0.70),
                p(0.84, -0.70),
                p(0.18, 0.04),
                p(0.18, 0.72),
                p(-0.18, 0.52),
                p(-0.18, 0.04),
                p(-0.84, -0.70),
            ];
            painter.add(egui::Shape::line(funnel, stroke));
        }
        UiIcon::Sort => {
            // 左：下向き矢印、右：上向き矢印
            painter.line_segment([p(-0.42, -0.74), p(-0.42, 0.74)], stroke);
            let down = vec![p(-0.76, 0.36), p(-0.42, 0.74), p(-0.08, 0.36)];
            painter.add(egui::Shape::line(down, stroke));
            painter.line_segment([p(0.42, 0.74), p(0.42, -0.74)], stroke);
            let up = vec![p(0.08, -0.36), p(0.42, -0.74), p(0.76, -0.36)];
            painter.add(egui::Shape::line(up, stroke));
        }
        UiIcon::Sidebar { active } => {
            let outer = Rect::from_min_max(p(-0.95, -0.78), p(0.95, 0.78));
            if active {
                let left = Rect::from_min_max(outer.min, Pos2::new(p(-0.28, 0.0).x, outer.max.y));
                painter.rect_filled(
                    left,
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64),
                );
            }
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.28, -0.78), p(-0.28, 0.78)], stroke);
        }
        UiIcon::Minimap { active } => {
            let outer = Rect::from_min_max(p(-0.95, -0.78), p(0.95, 0.78));
            if active {
                let right = Rect::from_min_max(Pos2::new(p(0.28, 0.0).x, outer.min.y), outer.max);
                painter.rect_filled(
                    right,
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 64),
                );
            }
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(0.28, -0.78), p(0.28, 0.78)], stroke);
        }
        UiIcon::Maximize => {
            let tl = vec![p(-0.80, -0.34), p(-0.80, -0.80), p(-0.34, -0.80)];
            let tr = vec![p(0.34, -0.80), p(0.80, -0.80), p(0.80, -0.34)];
            let br = vec![p(0.80, 0.34), p(0.80, 0.80), p(0.34, 0.80)];
            let bl = vec![p(-0.34, 0.80), p(-0.80, 0.80), p(-0.80, 0.34)];
            painter.add(egui::Shape::line(tl, stroke));
            painter.add(egui::Shape::line(tr, stroke));
            painter.add(egui::Shape::line(br, stroke));
            painter.add(egui::Shape::line(bl, stroke));
        }
        UiIcon::Minimize => {
            painter.line_segment([p(-0.72, 0.38), p(0.72, 0.38)], stroke);
        }
        UiIcon::Pin => {
            let head = vec![
                p(-0.44, -0.78),
                p(0.44, -0.78),
                p(0.28, -0.16),
                p(0.60, 0.16),
                p(-0.60, 0.16),
                p(-0.28, -0.16),
                p(-0.44, -0.78),
            ];
            painter.add(egui::Shape::line(head, stroke));
            painter.line_segment([p(0.0, 0.16), p(0.0, 0.86)], stroke);
        }
        UiIcon::CollapseAll => {
            let top_chevron = vec![p(-0.46, -0.78), p(0.0, -0.30), p(0.46, -0.78)];
            painter.add(egui::Shape::line(top_chevron, stroke));
            painter.line_segment([p(-0.76, 0.0), p(0.76, 0.0)], stroke);
            let bot_chevron = vec![p(-0.46, 0.78), p(0.0, 0.30), p(0.46, 0.78)];
            painter.add(egui::Shape::line(bot_chevron, stroke));
        }
        UiIcon::ArrowUp => {
            painter.line_segment([p(0.0, 0.78), p(0.0, -0.74)], stroke);
            let head = vec![p(-0.56, -0.20), p(0.0, -0.78), p(0.56, -0.20)];
            painter.add(egui::Shape::line(head, stroke));
        }
        UiIcon::ArrowDown => {
            painter.line_segment([p(0.0, -0.78), p(0.0, 0.74)], stroke);
            let head = vec![p(-0.56, 0.20), p(0.0, 0.78), p(0.56, 0.20)];
            painter.add(egui::Shape::line(head, stroke));
        }
        UiIcon::ArrowLeft => {
            painter.line_segment([p(0.78, 0.0), p(-0.74, 0.0)], stroke);
            let head = vec![p(-0.20, -0.56), p(-0.78, 0.0), p(-0.20, 0.56)];
            painter.add(egui::Shape::line(head, stroke));
        }
        UiIcon::ArrowRight => {
            painter.line_segment([p(-0.78, 0.0), p(0.74, 0.0)], stroke);
            let head = vec![p(0.20, -0.56), p(0.78, 0.0), p(0.20, 0.56)];
            painter.add(egui::Shape::line(head, stroke));
        }
        UiIcon::ChevronUp => {
            let pts = vec![p(-0.62, 0.30), p(0.0, -0.34), p(0.62, 0.30)];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::ChevronDown => {
            let pts = vec![p(-0.62, -0.30), p(0.0, 0.34), p(0.62, -0.30)];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::ChevronLeft => {
            let pts = vec![p(0.30, -0.62), p(-0.34, 0.0), p(0.30, 0.62)];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::ChevronRight => {
            let pts = vec![p(-0.30, -0.62), p(0.34, 0.0), p(-0.30, 0.62)];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::SwapHorizontal => {
            painter.line_segment([p(-0.78, -0.34), p(0.78, -0.34)], stroke);
            let top_head = vec![p(0.38, -0.72), p(0.78, -0.34), p(0.38, 0.04)];
            painter.add(egui::Shape::line(top_head, stroke));
            painter.line_segment([p(0.78, 0.36), p(-0.78, 0.36)], stroke);
            let bot_head = vec![p(-0.38, -0.02), p(-0.78, 0.36), p(-0.38, 0.74)];
            painter.add(egui::Shape::line(bot_head, stroke));
        }
        UiIcon::Home => {
            let roof = vec![p(-0.88, -0.04), p(0.0, -0.82), p(0.88, -0.04)];
            painter.add(egui::Shape::line(roof, stroke));
            let body = vec![
                p(-0.64, -0.20),
                p(-0.64, 0.78),
                p(0.64, 0.78),
                p(0.64, -0.20),
            ];
            painter.add(egui::Shape::line(body, stroke));
            let door = vec![p(-0.22, 0.78), p(-0.22, 0.22), p(0.22, 0.22), p(0.22, 0.78)];
            painter.add(egui::Shape::line(door, stroke));
        }
        UiIcon::Menu => {
            painter.line_segment([p(-0.78, -0.56), p(0.78, -0.56)], stroke);
            painter.line_segment([p(-0.78, 0.0), p(0.78, 0.0)], stroke);
            painter.line_segment([p(-0.78, 0.56), p(0.78, 0.56)], stroke);
        }
        UiIcon::MoreHorizontal => {
            let dot_r = (s * 0.92).max(1.2);
            painter.circle_filled(p(-0.60, 0.0), dot_r, color);
            painter.circle_filled(p(0.0, 0.0), dot_r, color);
            painter.circle_filled(p(0.60, 0.0), dot_r, color);
        }
        UiIcon::MoreVertical => {
            let dot_r = (s * 0.92).max(1.2);
            painter.circle_filled(p(0.0, -0.60), dot_r, color);
            painter.circle_filled(p(0.0, 0.0), dot_r, color);
            painter.circle_filled(p(0.0, 0.60), dot_r, color);
        }
        UiIcon::ExternalLink => {
            let box_pts = vec![
                p(-0.10, -0.78),
                p(-0.84, -0.78),
                p(-0.84, 0.84),
                p(0.78, 0.84),
                p(0.78, 0.10),
            ];
            painter.add(egui::Shape::line(box_pts, stroke));
            painter.line_segment([p(-0.08, 0.08), p(0.84, -0.84)], stroke);
            painter.line_segment([p(0.26, -0.84), p(0.84, -0.84)], stroke);
            painter.line_segment([p(0.84, -0.84), p(0.84, -0.26)], stroke);
        }
        UiIcon::Pencil => {
            let body = vec![
                p(-0.82, 0.82),
                p(-0.66, 0.28),
                p(0.46, -0.84),
                p(0.84, -0.46),
                p(-0.28, 0.66),
                p(-0.82, 0.82),
            ];
            painter.add(egui::Shape::line(body, stroke));
            painter.line_segment([p(0.24, -0.62), p(0.62, -0.24)], stroke);
        }
        UiIcon::Copy => {
            let front = Rect::from_min_max(p(-0.28, -0.32), p(0.76, 0.84));
            painter.rect_stroke(
                front,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            let back = vec![
                p(0.28, -0.32),
                p(0.28, -0.82),
                p(-0.74, -0.82),
                p(-0.74, 0.32),
                p(-0.28, 0.32),
            ];
            painter.add(egui::Shape::line(back, stroke));
        }
        UiIcon::Scissors => {
            painter.circle_stroke(p(-0.54, -0.48), r * 0.28, stroke);
            painter.circle_stroke(p(-0.54, 0.48), r * 0.28, stroke);
            painter.line_segment([p(-0.30, -0.32), p(0.82, 0.52)], stroke);
            painter.line_segment([p(-0.30, 0.32), p(0.82, -0.52)], stroke);
        }
        UiIcon::Clipboard => {
            let board = Rect::from_min_max(p(-0.66, -0.58), p(0.66, 0.82));
            painter.rect_stroke(
                board,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let clip = Rect::from_min_max(p(-0.30, -0.82), p(0.30, -0.44));
            painter.rect_stroke(
                clip,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.34, 0.02), p(0.34, 0.02)], stroke);
            painter.line_segment([p(-0.34, 0.38), p(0.20, 0.38)], stroke);
        }
        UiIcon::SelectAll => {
            let outer = Rect::from_min_max(p(-0.82, -0.82), p(0.82, 0.82));
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.46, -0.36), p(0.46, -0.36)], stroke);
            painter.line_segment([p(-0.46, 0.0), p(0.46, 0.0)], stroke);
            painter.line_segment([p(-0.46, 0.36), p(0.24, 0.36)], stroke);
        }
        UiIcon::Save => {
            let outer = vec![
                p(-0.82, -0.82),
                p(0.46, -0.82),
                p(0.82, -0.46),
                p(0.82, 0.82),
                p(-0.82, 0.82),
                p(-0.82, -0.82),
            ];
            painter.add(egui::Shape::line(outer, stroke));
            let shutter = Rect::from_min_max(p(-0.46, -0.82), p(0.30, -0.34));
            painter.rect_stroke(
                shutter,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            let label_box = Rect::from_min_max(p(-0.52, 0.12), p(0.52, 0.82));
            painter.rect_stroke(
                label_box,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Trash => {
            painter.line_segment([p(-0.76, -0.48), p(0.76, -0.48)], stroke);
            let lid = vec![
                p(-0.28, -0.48),
                p(-0.28, -0.78),
                p(0.28, -0.78),
                p(0.28, -0.48),
            ];
            painter.add(egui::Shape::line(lid, stroke));
            let bin = vec![
                p(-0.56, -0.48),
                p(-0.46, 0.78),
                p(0.46, 0.78),
                p(0.56, -0.48),
            ];
            painter.add(egui::Shape::line(bin, stroke));
            painter.line_segment([p(-0.16, -0.14), p(-0.14, 0.46)], stroke);
            painter.line_segment([p(0.16, -0.14), p(0.14, 0.46)], stroke);
        }
        UiIcon::Plus => {
            painter.line_segment([p(0.0, -0.68), p(0.0, 0.68)], stroke);
            painter.line_segment([p(-0.68, 0.0), p(0.68, 0.0)], stroke);
        }
        UiIcon::Minus => {
            painter.line_segment([p(-0.68, 0.0), p(0.68, 0.0)], stroke);
        }
        UiIcon::Close => {
            painter.line_segment([p(-0.64, -0.64), p(0.64, 0.64)], stroke);
            painter.line_segment([p(0.64, -0.64), p(-0.64, 0.64)], stroke);
        }
        UiIcon::Undo => {
            let head = vec![p(-0.34, -0.72), p(-0.80, -0.32), p(-0.34, 0.08)];
            painter.add(egui::Shape::line(head, stroke));
            let body = vec![
                p(-0.78, -0.32),
                p(0.28, -0.32),
                p(0.62, -0.18),
                p(0.76, 0.14),
                p(0.62, 0.48),
                p(0.28, 0.62),
                p(-0.34, 0.62),
            ];
            painter.add(egui::Shape::line(body, stroke));
        }
        UiIcon::Redo => {
            let head = vec![p(0.34, -0.72), p(0.80, -0.32), p(0.34, 0.08)];
            painter.add(egui::Shape::line(head, stroke));
            let body = vec![
                p(0.78, -0.32),
                p(-0.28, -0.32),
                p(-0.62, -0.18),
                p(-0.76, 0.14),
                p(-0.62, 0.48),
                p(-0.28, 0.62),
                p(0.34, 0.62),
            ];
            painter.add(egui::Shape::line(body, stroke));
        }
        UiIcon::Download => {
            painter.line_segment([p(0.0, -0.82), p(0.0, 0.32)], stroke);
            let head = vec![p(-0.46, -0.14), p(0.0, 0.34), p(0.46, -0.14)];
            painter.add(egui::Shape::line(head, stroke));
            let tray = vec![p(-0.80, 0.36), p(-0.80, 0.78), p(0.80, 0.78), p(0.80, 0.36)];
            painter.add(egui::Shape::line(tray, stroke));
        }
        UiIcon::Upload => {
            painter.line_segment([p(0.0, 0.34), p(0.0, -0.78)], stroke);
            let head = vec![p(-0.46, -0.32), p(0.0, -0.80), p(0.46, -0.32)];
            painter.add(egui::Shape::line(head, stroke));
            let tray = vec![p(-0.80, 0.36), p(-0.80, 0.78), p(0.80, 0.78), p(0.80, 0.36)];
            painter.add(egui::Shape::line(tray, stroke));
        }
        UiIcon::Refresh => {
            let segs = 12;
            let start = -0.35_f32;
            let end = std::f32::consts::TAU - 0.95;
            let mut pts = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = start + (end - start) * t;
                let (sn, cs) = ang.sin_cos();
                pts.push(Pos2::new(c.x + cs * r * 0.78, c.y + sn * r * 0.78));
            }
            painter.add(egui::Shape::line(pts, stroke));
            let tip = p(0.74, -0.28);
            painter.line_segment([tip, p(0.38, -0.32)], stroke);
            painter.line_segment([tip, p(0.78, -0.68)], stroke);
        }
        UiIcon::Sync => {
            let segs = 10;
            let mut top_arc = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = std::f32::consts::PI * (1.06 - 0.80 * t);
                let (sn, cs) = ang.sin_cos();
                top_arc.push(Pos2::new(c.x + cs * r * 0.78, c.y - sn * r * 0.78));
            }
            painter.add(egui::Shape::line(top_arc, stroke));
            let top_tip = p(0.62, -0.44);
            painter.line_segment([top_tip, p(0.28, -0.42)], stroke);
            painter.line_segment([top_tip, p(0.62, -0.78)], stroke);

            let mut bot_arc = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = (i as f32) / (segs as f32);
                let ang = std::f32::consts::PI * (0.06 - 0.80 * t);
                let (sn, cs) = ang.sin_cos();
                bot_arc.push(Pos2::new(c.x + cs * r * 0.78, c.y - sn * r * 0.78));
            }
            painter.add(egui::Shape::line(bot_arc, stroke));
            let bot_tip = p(-0.62, 0.44);
            painter.line_segment([bot_tip, p(-0.28, 0.42)], stroke);
            painter.line_segment([bot_tip, p(-0.62, 0.78)], stroke);
        }
        UiIcon::Printer => {
            let body = Rect::from_min_max(p(-0.82, -0.18), p(0.82, 0.44));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let top = Rect::from_min_max(p(-0.48, -0.78), p(0.48, -0.18));
            painter.rect_stroke(top, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            let paper = Rect::from_min_max(p(-0.48, 0.24), p(0.48, 0.80));
            painter.rect_stroke(
                paper,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Check => {
            let check = vec![p(-0.72, 0.04), p(-0.20, 0.54), p(0.74, -0.46)];
            painter.add(egui::Shape::line(check, stroke));
        }
        UiIcon::CheckCircle => {
            painter.circle_stroke(c, r * 0.84, stroke);
            let check = vec![p(-0.42, 0.04), p(-0.10, 0.36), p(0.46, -0.30)];
            painter.add(egui::Shape::line(check, stroke));
        }
        UiIcon::XCircle => {
            painter.circle_stroke(c, r * 0.84, stroke);
            painter.line_segment([p(-0.34, -0.34), p(0.34, 0.34)], stroke);
            painter.line_segment([p(0.34, -0.34), p(-0.34, 0.34)], stroke);
        }
        UiIcon::Info => {
            painter.circle_stroke(c, r * 0.84, stroke);
            painter.circle_filled(p(0.0, -0.38), (s * 0.72).max(1.0), color);
            painter.line_segment([p(0.0, -0.06), p(0.0, 0.46)], stroke);
        }
        UiIcon::HelpCircle => {
            painter.circle_stroke(c, r * 0.84, stroke);
            let q = vec![
                p(-0.26, -0.30),
                p(-0.14, -0.48),
                p(0.14, -0.48),
                p(0.28, -0.30),
                p(0.22, -0.08),
                p(0.0, 0.06),
                p(0.0, 0.22),
            ];
            painter.add(egui::Shape::line(q, stroke));
            painter.circle_filled(p(0.0, 0.48), (s * 0.72).max(1.0), color);
        }
        UiIcon::AlertTriangle => {
            let tri = vec![p(0.0, -0.84), p(0.92, 0.76), p(-0.92, 0.76), p(0.0, -0.84)];
            painter.add(egui::Shape::line(tri, stroke));
            painter.line_segment([p(0.0, -0.28), p(0.0, 0.24)], stroke);
            painter.circle_filled(p(0.0, 0.50), (s * 0.72).max(1.0), color);
        }
        UiIcon::Bell => {
            let bell = vec![
                p(-0.76, 0.48),
                p(-0.54, 0.16),
                p(-0.54, -0.26),
                p(-0.34, -0.64),
                p(0.0, -0.78),
                p(0.34, -0.64),
                p(0.54, -0.26),
                p(0.54, 0.16),
                p(0.76, 0.48),
                p(-0.76, 0.48),
            ];
            painter.add(egui::Shape::line(bell, stroke));
            let clapper = vec![p(-0.20, 0.50), p(0.0, 0.78), p(0.20, 0.50)];
            painter.add(egui::Shape::line(clapper, stroke));
        }
        UiIcon::Lightbulb => {
            let bulb = vec![
                p(-0.28, 0.36),
                p(-0.56, 0.06),
                p(-0.60, -0.32),
                p(-0.38, -0.70),
                p(0.0, -0.84),
                p(0.38, -0.70),
                p(0.60, -0.32),
                p(0.56, 0.06),
                p(0.28, 0.36),
                p(-0.28, 0.36),
            ];
            painter.add(egui::Shape::line(bulb, stroke));
            painter.line_segment([p(-0.24, 0.60), p(0.24, 0.60)], stroke);
            painter.line_segment([p(-0.16, 0.82), p(0.16, 0.82)], stroke);
        }
        UiIcon::Sparkles => {
            let star = vec![
                p(-0.12, -0.82),
                p(0.06, -0.18),
                p(0.64, 0.02),
                p(0.06, 0.22),
                p(-0.12, 0.86),
                p(-0.30, 0.22),
                p(-0.88, 0.02),
                p(-0.30, -0.18),
                p(-0.12, -0.82),
            ];
            painter.add(egui::Shape::line(star, stroke));
            painter.line_segment([p(0.62, -0.84), p(0.62, -0.36)], stroke);
            painter.line_segment([p(0.38, -0.60), p(0.86, -0.60)], stroke);
        }
        UiIcon::Gear => {
            painter.circle_stroke(c, r * 0.58, stroke);
            painter.circle_stroke(c, r * 0.24, stroke);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (sn, cs) = ang.sin_cos();
                let a = Pos2::new(c.x + cs * r * 0.62, c.y + sn * r * 0.62);
                let b = Pos2::new(c.x + cs * r * 0.96, c.y + sn * r * 0.96);
                painter.line_segment([a, b], stroke);
            }
        }
        UiIcon::Sliders => {
            let rows = [
                (-0.60_f32, -0.28_f32),
                (0.0_f32, 0.36_f32),
                (0.60_f32, -0.45_f32),
            ];
            let knob_r = r * 0.23;
            for (y, kx) in rows {
                let left_end = kx - 0.23;
                let right_start = kx + 0.23;
                if left_end > -0.95 {
                    painter.line_segment([p(-0.95, y), p(left_end, y)], stroke);
                }
                if right_start < 0.95 {
                    painter.line_segment([p(right_start, y), p(0.95, y)], stroke);
                }
                painter.circle_stroke(p(kx, y), knob_r, stroke);
            }
        }
        UiIcon::Wrench => {
            let arc = vec![
                p(0.76, -0.18),
                p(0.82, -0.46),
                p(0.42, -0.30),
                p(0.30, -0.42),
                p(0.46, -0.82),
                p(0.18, -0.76),
                p(-0.08, -0.34),
                p(-0.82, 0.42),
                p(-0.42, 0.82),
                p(0.34, 0.08),
                p(0.76, -0.18),
            ];
            painter.add(egui::Shape::line(arc, stroke));
        }
        UiIcon::Keyboard => {
            let outer = Rect::from_min_max(p(-0.96, -0.62), p(0.96, 0.62));
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [-0.58_f32, -0.19, 0.19, 0.58] {
                painter.line_segment([p(x - 0.08, -0.22), p(x + 0.08, -0.22)], stroke);
            }
            painter.line_segment([p(-0.56, 0.22), p(0.56, 0.22)], stroke);
        }
        UiIcon::Eye => {
            let top = vec![
                p(-0.95, 0.0),
                p(-0.50, -0.52),
                p(0.0, -0.66),
                p(0.50, -0.52),
                p(0.95, 0.0),
            ];
            let bot = vec![
                p(-0.95, 0.0),
                p(-0.50, 0.52),
                p(0.0, 0.66),
                p(0.50, 0.52),
                p(0.95, 0.0),
            ];
            painter.add(egui::Shape::line(top, stroke));
            painter.add(egui::Shape::line(bot, stroke));
            painter.circle_stroke(c, r * 0.28, stroke);
        }
        UiIcon::EyeOff => {
            let top = vec![
                p(-0.95, 0.0),
                p(-0.50, -0.52),
                p(0.0, -0.66),
                p(0.50, -0.52),
                p(0.95, 0.0),
            ];
            let bot = vec![
                p(-0.95, 0.0),
                p(-0.50, 0.52),
                p(0.0, 0.66),
                p(0.50, 0.52),
                p(0.95, 0.0),
            ];
            painter.add(egui::Shape::line(top, stroke));
            painter.add(egui::Shape::line(bot, stroke));
            painter.line_segment([p(-0.76, -0.76), p(0.76, 0.76)], stroke);
        }
        UiIcon::Sun => {
            painter.circle_stroke(c, r * 0.42, stroke);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (sn, cs) = ang.sin_cos();
                let a = Pos2::new(c.x + cs * r * 0.66, c.y + sn * r * 0.66);
                let b = Pos2::new(c.x + cs * r * 0.96, c.y + sn * r * 0.96);
                painter.line_segment([a, b], stroke);
            }
        }
        UiIcon::Moon => {
            let pts = vec![
                p(0.18, -0.82),
                p(-0.22, -0.74),
                p(-0.58, -0.46),
                p(-0.76, -0.02),
                p(-0.68, 0.46),
                p(-0.34, 0.78),
                p(0.14, 0.86),
                p(0.58, 0.68),
                p(0.78, 0.34),
                p(0.38, 0.40),
                p(0.0, 0.24),
                p(-0.18, -0.14),
                p(-0.10, -0.54),
                p(0.18, -0.82),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Lock => {
            let body = Rect::from_min_max(p(-0.68, -0.10), p(0.68, 0.80));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let shackle = vec![
                p(-0.40, -0.10),
                p(-0.40, -0.52),
                p(-0.22, -0.78),
                p(0.22, -0.78),
                p(0.40, -0.52),
                p(0.40, -0.10),
            ];
            painter.add(egui::Shape::line(shackle, stroke));
            painter.circle_filled(p(0.0, 0.35), (s * 0.85).max(1.1), color);
        }
        UiIcon::Unlock => {
            let body = Rect::from_min_max(p(-0.68, -0.10), p(0.68, 0.80));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let shackle = vec![
                p(-0.40, -0.10),
                p(-0.40, -0.52),
                p(-0.22, -0.78),
                p(0.22, -0.78),
                p(0.40, -0.52),
            ];
            painter.add(egui::Shape::line(shackle, stroke));
            painter.circle_filled(p(0.0, 0.35), (s * 0.85).max(1.1), color);
        }
        UiIcon::Zap => {
            let bolt = vec![
                p(0.16, -0.88),
                p(-0.62, 0.10),
                p(-0.02, 0.10),
                p(-0.16, 0.88),
                p(0.62, -0.10),
                p(0.02, -0.10),
                p(0.16, -0.88),
            ];
            painter.add(egui::Shape::line(bolt, stroke));
        }
        UiIcon::Play => {
            let tri = vec![
                p(-0.52, -0.70),
                p(0.68, 0.0),
                p(-0.52, 0.70),
                p(-0.52, -0.70),
            ];
            painter.add(egui::Shape::line(tri, stroke));
        }
        UiIcon::Pause => {
            painter.line_segment([p(-0.38, -0.68), p(-0.38, 0.68)], stroke);
            painter.line_segment([p(0.38, -0.68), p(0.38, 0.68)], stroke);
        }
        UiIcon::Stop => {
            let box_rect = Rect::from_min_max(p(-0.62, -0.62), p(0.62, 0.62));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::SkipForward => {
            let tri = vec![
                p(-0.74, -0.66),
                p(0.26, 0.0),
                p(-0.74, 0.66),
                p(-0.74, -0.66),
            ];
            painter.add(egui::Shape::line(tri, stroke));
            painter.line_segment([p(0.58, -0.66), p(0.58, 0.66)], stroke);
        }
        UiIcon::VolumeOn => {
            let body = vec![
                p(-0.92, -0.32),
                p(-0.48, -0.32),
                p(-0.04, -0.74),
                p(-0.04, 0.74),
                p(-0.48, 0.32),
                p(-0.92, 0.32),
                p(-0.92, -0.32),
            ];
            painter.add(egui::Shape::line(body, stroke));
            let wave1 = vec![p(0.28, -0.30), p(0.44, 0.0), p(0.28, 0.30)];
            let wave2 = vec![p(0.56, -0.58), p(0.84, -0.22), p(0.84, 0.22), p(0.56, 0.58)];
            painter.add(egui::Shape::line(wave1, stroke));
            painter.add(egui::Shape::line(wave2, stroke));
        }
        UiIcon::VolumeMuted => {
            let body = vec![
                p(-0.92, -0.32),
                p(-0.48, -0.32),
                p(-0.04, -0.74),
                p(-0.04, 0.74),
                p(-0.48, 0.32),
                p(-0.92, 0.32),
                p(-0.92, -0.32),
            ];
            painter.add(egui::Shape::line(body, stroke));
            painter.line_segment([p(0.26, -0.32), p(0.88, 0.32)], stroke);
            painter.line_segment([p(0.88, -0.32), p(0.26, 0.32)], stroke);
        }
        UiIcon::Stopwatch => {
            painter.line_segment([p(-0.28, -0.92), p(0.28, -0.92)], stroke);
            painter.line_segment([p(0.0, -0.92), p(0.0, -0.62)], stroke);
            let dial_center = p(0.0, 0.14);
            painter.circle_stroke(dial_center, r * 0.76, stroke);
            let hands = vec![p(0.0, -0.26), dial_center, p(0.32, 0.34)];
            painter.add(egui::Shape::line(hands, stroke));
        }
        UiIcon::Clock => {
            painter.circle_stroke(c, r * 0.84, stroke);
            let hands = vec![p(0.0, -0.44), c, p(0.38, 0.20)];
            painter.add(egui::Shape::line(hands, stroke));
        }
        UiIcon::GitBranch => {
            let node_r = r * 0.24;
            let top_left = p(-0.46, -0.58);
            let bot_left = p(-0.46, 0.58);
            let top_right = p(0.50, -0.46);
            painter.circle_stroke(top_left, node_r, stroke);
            painter.circle_stroke(bot_left, node_r, stroke);
            painter.circle_stroke(top_right, node_r, stroke);
            painter.line_segment([p(-0.46, -0.34), p(-0.46, 0.34)], stroke);
            let branch = vec![
                p(-0.46, 0.34),
                p(-0.46, 0.14),
                p(-0.18, -0.02),
                p(0.32, -0.02),
                p(0.50, -0.22),
            ];
            painter.add(egui::Shape::line(branch, stroke));
        }
        UiIcon::Diagram => {
            let top = Rect::from_min_max(p(-0.34, -0.82), p(0.34, -0.30));
            let bl = Rect::from_min_max(p(-0.84, 0.30), p(-0.16, 0.82));
            let br = Rect::from_min_max(p(0.16, 0.30), p(0.84, 0.82));
            painter.rect_stroke(top, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(bl, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(br, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment([p(0.0, -0.30), p(0.0, 0.0)], stroke);
            painter.line_segment([p(-0.50, 0.0), p(0.50, 0.0)], stroke);
            painter.line_segment([p(-0.50, 0.0), p(-0.50, 0.30)], stroke);
            painter.line_segment([p(0.50, 0.0), p(0.50, 0.30)], stroke);
        }
        UiIcon::Package => {
            let hex = vec![
                p(0.0, -0.86),
                p(0.78, -0.44),
                p(0.78, 0.44),
                p(0.0, 0.86),
                p(-0.78, 0.44),
                p(-0.78, -0.44),
                p(0.0, -0.86),
            ];
            painter.add(egui::Shape::line(hex, stroke));
            painter.line_segment([p(-0.78, -0.44), p(0.0, 0.0)], stroke);
            painter.line_segment([p(0.78, -0.44), p(0.0, 0.0)], stroke);
            painter.line_segment([p(0.0, 0.0), p(0.0, 0.86)], stroke);
        }
        UiIcon::Cloud => {
            let pts = vec![
                p(-0.54, 0.56),
                p(0.58, 0.56),
                p(0.82, 0.42),
                p(0.86, 0.12),
                p(0.68, -0.10),
                p(0.42, -0.12),
                p(0.32, -0.44),
                p(0.04, -0.62),
                p(-0.28, -0.56),
                p(-0.46, -0.28),
                p(-0.74, -0.16),
                p(-0.86, 0.14),
                p(-0.76, 0.44),
                p(-0.54, 0.56),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Link => {
            let left = Rect::from_min_max(p(-0.88, -0.26), p(0.06, 0.38));
            let right = Rect::from_min_max(p(-0.06, -0.38), p(0.88, 0.26));
            painter.rect_stroke(
                left,
                CornerRadius::same(4),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                right,
                CornerRadius::same(4),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Terminal => {
            let frame = Rect::from_min_max(p(-0.90, -0.70), p(0.90, 0.70));
            painter.rect_stroke(
                frame,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let prompt = vec![p(-0.56, -0.28), p(-0.18, 0.04), p(-0.56, 0.36)];
            painter.add(egui::Shape::line(prompt, stroke));
            painter.line_segment([p(0.04, 0.34), p(0.56, 0.34)], stroke);
        }
        UiIcon::Calendar => {
            let body = Rect::from_min_max(p(-0.82, -0.58), p(0.82, 0.80));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([p(-0.82, -0.14), p(0.82, -0.14)], stroke);
            painter.line_segment([p(-0.42, -0.84), p(-0.42, -0.40)], stroke);
            painter.line_segment([p(0.42, -0.84), p(0.42, -0.40)], stroke);
        }
        UiIcon::Star => {
            let mut pts = Vec::with_capacity(11);
            for i in 0..=10 {
                let rad = if i % 2 == 0 { 0.88 } else { 0.38 };
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let (sn, cs) = ang.sin_cos();
                pts.push(p(cs * rad, sn * rad));
            }
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Bookmark => {
            let pts = vec![
                p(-0.56, -0.82),
                p(0.56, -0.82),
                p(0.56, 0.82),
                p(0.0, 0.34),
                p(-0.56, 0.82),
                p(-0.56, -0.82),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        UiIcon::Tag => {
            let pts = vec![
                p(-0.82, -0.10),
                p(-0.82, -0.82),
                p(-0.10, -0.82),
                p(0.82, 0.10),
                p(0.10, 0.82),
                p(-0.82, -0.10),
            ];
            painter.add(egui::Shape::line(pts, stroke));
            painter.circle_filled(p(-0.42, -0.42), (s * 0.72).max(1.0), color);
        }
    }
}

/// 単色線画アイコンを独立したウィジェットとして描画します。
pub fn ui_icon(ui: &mut egui::Ui, icon: UiIcon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_ui_icon(ui.painter(), rect, icon, color);
    }
    resp
}

/// 単色線画アイコン付きの見出し（`ui.heading` 相当）を描画します。
pub fn ui_icon_heading(ui: &mut egui::Ui, icon: UiIcon, title: &str) {
    let color = ui.visuals().strong_text_color();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui_icon(ui, icon, 18.0, color);
        ui.heading(title);
    });
}

/// 単色線画アイコン付きの標準ボタンを描画します。
///
/// `label` が空文字の場合はアイコンのみのコンパクトなボタンになります。
pub fn ui_icon_button(ui: &mut egui::Ui, icon: UiIcon, label: &str) -> egui::Response {
    ui_icon_button_colored(ui, icon, label, None, None)
}

/// 単色線画アイコン付きのボタンを、任意の背景色・前景色指定で描画します。
///
/// `label` が空文字の場合はアイコンのみのコンパクトなボタンになります。
pub fn ui_icon_button_colored(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    bg_override: Option<Color32>,
    fg_override: Option<Color32>,
) -> egui::Response {
    let pad = ui.spacing().button_padding;
    let icon_size = 14.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 6.0 };
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley_color = fg_override.unwrap_or_else(|| ui.visuals().text_color());
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_string(), font_id, galley_color),
        )
    };
    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let text_h = galley.as_ref().map(|g| g.size().y).unwrap_or(icon_size);
    let desired = Vec2::new(
        pad.x * 2.0 + icon_size + gap + text_w,
        (pad.y * 2.0 + text_h.max(icon_size)).max(ui.spacing().interact_size.y),
    );
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&resp);
        let bg = bg_override.unwrap_or(visuals.weak_bg_fill);
        let stroke =
            if bg_override.is_some() && !resp.hovered() && !resp.is_pointer_button_down_on() {
                Stroke::NONE
            } else {
                visuals.bg_stroke
            };
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            bg,
            stroke,
            egui::StrokeKind::Inside,
        );
        let fg = fg_override.unwrap_or_else(|| visuals.text_color());
        let icon_center_x = if label.is_empty() {
            rect.center().x
        } else {
            rect.left() + pad.x + icon_size * 0.5
        };
        let icon_rect = Rect::from_center_size(
            Pos2::new(icon_center_x, rect.center().y),
            Vec2::splat(icon_size),
        );
        paint_ui_icon(ui.painter(), icon_rect, icon, fg);
        if let Some(g) = galley {
            let text_pos = Pos2::new(icon_rect.right() + gap, rect.center().y - g.size().y * 0.5);
            ui.painter().galley(text_pos, g, fg);
        }
    }
    resp
}

/// 単色線画アイコン付きの選択可能ラベル（タブ・トグル・設定カテゴリ用）を描画します。
///
/// `label` が空文字の場合はアイコンのみのコンパクトなトグルボタンになります。
pub fn ui_icon_selectable(
    ui: &mut egui::Ui,
    selected: bool,
    icon: UiIcon,
    label: &str,
) -> egui::Response {
    let pad = ui.spacing().button_padding;
    let icon_size = 14.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 5.0 };
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_string(), font_id, ui.visuals().text_color()),
        )
    };
    let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
    let text_h = galley.as_ref().map(|g| g.size().y).unwrap_or(icon_size);
    let desired = Vec2::new(
        (pad.x * 2.0 + icon_size + gap + text_w).max(ui.available_width().min(0.0)),
        (pad.y * 2.0 + text_h.max(icon_size)).max(ui.spacing().interact_size.y),
    );
    let width = if ui.layout().horizontal_justify() {
        ui.available_width().max(desired.x)
    } else {
        desired.x
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, desired.y), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&resp, selected);
        let bg = if selected {
            visuals.weak_bg_fill
        } else if resp.hovered() {
            visuals.bg_fill
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected || resp.hovered() {
            visuals.bg_stroke
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            bg,
            stroke,
            egui::StrokeKind::Inside,
        );
        let fg = visuals.text_color();
        let icon_center_x = if label.is_empty() {
            rect.center().x
        } else {
            rect.left() + pad.x + icon_size * 0.5
        };
        let icon_rect = Rect::from_center_size(
            Pos2::new(icon_center_x, rect.center().y),
            Vec2::splat(icon_size),
        );
        paint_ui_icon(ui.painter(), icon_rect, icon, fg);
        if let Some(g) = galley {
            let text_pos = Pos2::new(icon_rect.right() + gap, rect.center().y - g.size().y * 0.5);
            ui.painter().galley(text_pos, g, fg);
        }
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_ui_icons_render_without_panic() {
        let icons = [
            UiIcon::Folder,
            UiIcon::FolderOpen,
            UiIcon::FileText,
            UiIcon::FilePlus,
            UiIcon::Search,
            UiIcon::ZoomIn,
            UiIcon::ZoomOut,
            UiIcon::Outline,
            UiIcon::Filter,
            UiIcon::Sort,
            UiIcon::Sidebar { active: true },
            UiIcon::Sidebar { active: false },
            UiIcon::Minimap { active: true },
            UiIcon::Minimap { active: false },
            UiIcon::Maximize,
            UiIcon::Minimize,
            UiIcon::Pin,
            UiIcon::CollapseAll,
            UiIcon::ArrowUp,
            UiIcon::ArrowDown,
            UiIcon::ArrowLeft,
            UiIcon::ArrowRight,
            UiIcon::ChevronUp,
            UiIcon::ChevronDown,
            UiIcon::ChevronLeft,
            UiIcon::ChevronRight,
            UiIcon::SwapHorizontal,
            UiIcon::Home,
            UiIcon::Menu,
            UiIcon::MoreHorizontal,
            UiIcon::MoreVertical,
            UiIcon::ExternalLink,
            UiIcon::Pencil,
            UiIcon::Copy,
            UiIcon::Scissors,
            UiIcon::Clipboard,
            UiIcon::SelectAll,
            UiIcon::Save,
            UiIcon::Trash,
            UiIcon::Plus,
            UiIcon::Minus,
            UiIcon::Close,
            UiIcon::Undo,
            UiIcon::Redo,
            UiIcon::Download,
            UiIcon::Upload,
            UiIcon::Refresh,
            UiIcon::Sync,
            UiIcon::Printer,
            UiIcon::Check,
            UiIcon::CheckCircle,
            UiIcon::XCircle,
            UiIcon::Info,
            UiIcon::HelpCircle,
            UiIcon::AlertTriangle,
            UiIcon::Bell,
            UiIcon::Lightbulb,
            UiIcon::Sparkles,
            UiIcon::Gear,
            UiIcon::Sliders,
            UiIcon::Wrench,
            UiIcon::Keyboard,
            UiIcon::Eye,
            UiIcon::EyeOff,
            UiIcon::Sun,
            UiIcon::Moon,
            UiIcon::Lock,
            UiIcon::Unlock,
            UiIcon::Zap,
            UiIcon::Play,
            UiIcon::Pause,
            UiIcon::Stop,
            UiIcon::SkipForward,
            UiIcon::VolumeOn,
            UiIcon::VolumeMuted,
            UiIcon::Stopwatch,
            UiIcon::Clock,
            UiIcon::GitBranch,
            UiIcon::Diagram,
            UiIcon::Package,
            UiIcon::Cloud,
            UiIcon::Link,
            UiIcon::Terminal,
            UiIcon::Calendar,
            UiIcon::Star,
            UiIcon::Bookmark,
            UiIcon::Tag,
        ];

        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for &icon in &icons {
                let _ = ui_icon(ui, icon, 14.0, Color32::WHITE);
            }
            ui_icon_heading(ui, UiIcon::Gear, "設定");
            let _ = ui_icon_button(ui, UiIcon::Save, "保存");
            let _ = ui_icon_button_colored(
                ui,
                UiIcon::CheckCircle,
                "",
                Some(Color32::DARK_GREEN),
                Some(Color32::WHITE),
            );
            let _ = ui_icon_selectable(ui, true, UiIcon::Sidebar { active: true }, "");
            let _ = ui_icon_selectable(ui, false, UiIcon::Minimap { active: false }, "Minimap");
        });
        output.textures_delta.clear();
    }
}
