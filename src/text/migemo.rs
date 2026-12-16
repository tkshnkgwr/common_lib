//! ローマ字日本語検索 (Migemo) モジュール。
//!
//! IME を ON にすることなく、アルファベット（ローマ字）入力から
//! ひらがな・カタカナ・内蔵辞書および SKK 辞書による漢字候補を横断検索する
//! 正規表現パターンを構築します。

use regex::Regex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// ローマ字からひらがな・カタカナへの変換テーブル要素。
struct RomajiEntry {
    romaji: &'static str,
    hiragana: &'static str,
    katakana: &'static str,
}

macro_rules! romaji_map {
    ( $( ($r:expr, $h:expr, $k:expr) ),* $(,)? ) => {
        &[
            $(
                RomajiEntry {
                    romaji: $r,
                    hiragana: $h,
                    katakana: $k,
                },
            )*
        ]
    };
}

/// ローマ字表記からひらがな・カタカナへの対応テーブル（最長一致用に3文字以上を優先配置）。
static ROMAJI_TABLE: &[RomajiEntry] = romaji_map![
    ("kya", "きゃ", "キャ"),
    ("kyu", "きゅ", "キュ"),
    ("kyo", "きょ", "キョ"),
    ("sha", "しゃ", "シャ"),
    ("shu", "しゅ", "シュ"),
    ("sho", "しょ", "ショ"),
    ("she", "しぇ", "シェ"),
    ("cha", "ちゃ", "チャ"),
    ("chu", "ちゅ", "チュ"),
    ("cho", "ちょ", "チョ"),
    ("che", "ちぇ", "チェ"),
    ("nya", "にゃ", "ニャ"),
    ("nyu", "にゅ", "ニュ"),
    ("nyo", "にょ", "ニョ"),
    ("hya", "ひゃ", "ヒャ"),
    ("hyu", "ひゅ", "ヒュ"),
    ("hyo", "ひょ", "ヒョ"),
    ("mya", "みゃ", "ミャ"),
    ("myu", "みゅ", "ミュ"),
    ("myo", "みょ", "ミョ"),
    ("rya", "りゃ", "リャ"),
    ("ryu", "りゅ", "リュ"),
    ("ryo", "りょ", "リョ"),
    ("gya", "ぎゃ", "ギャ"),
    ("gyu", "ぎゅ", "ギュ"),
    ("gyo", "ぎょ", "ギョ"),
    ("ja", "じゃ", "ジャ"),
    ("ju", "じゅ", "ジュ"),
    ("jo", "じょ", "ジョ"),
    ("jya", "じゃ", "ジャ"),
    ("jyu", "じゅ", "ジュ"),
    ("jyo", "じょ", "ジョ"),
    ("bya", "びゃ", "ビャ"),
    ("byu", "びゅ", "ビュ"),
    ("byo", "びょ", "ビョ"),
    ("pya", "ぴゃ", "ピャ"),
    ("pyu", "ぴゅ", "ピュ"),
    ("pyo", "ぴょ", "ピョ"),
    ("tsu", "つ", "ツ"),
    ("ka", "か", "カ"),
    ("ki", "き", "キ"),
    ("ku", "く", "ク"),
    ("ke", "け", "ケ"),
    ("ko", "こ", "コ"),
    ("sa", "さ", "サ"),
    ("si", "し", "シ"),
    ("shi", "し", "シ"),
    ("su", "す", "ス"),
    ("se", "せ", "セ"),
    ("so", "そ", "ソ"),
    ("ta", "た", "タ"),
    ("ti", "ち", "チ"),
    ("chi", "ち", "チ"),
    ("tu", "つ", "ツ"),
    ("te", "て", "テ"),
    ("to", "と", "ト"),
    ("na", "な", "ナ"),
    ("ni", "に", "ニ"),
    ("nu", "ぬ", "ヌ"),
    ("ne", "ね", "ネ"),
    ("no", "の", "ノ"),
    ("ha", "は", "ハ"),
    ("hi", "ひ", "ヒ"),
    ("fu", "ふ", "フ"),
    ("hu", "ふ", "フ"),
    ("he", "へ", "ヘ"),
    ("ho", "ほ", "ホ"),
    ("ma", "ま", "マ"),
    ("mi", "み", "ミ"),
    ("mu", "む", "ム"),
    ("me", "め", "メ"),
    ("mo", "も", "モ"),
    ("ya", "や", "ヤ"),
    ("yu", "ゆ", "ユ"),
    ("yo", "よ", "ヨ"),
    ("ra", "ら", "ラ"),
    ("ri", "り", "リ"),
    ("ru", "る", "ル"),
    ("re", "れ", "レ"),
    ("ro", "ろ", "ロ"),
    ("wa", "わ", "ワ"),
    ("wo", "を", "ヲ"),
    ("ga", "が", "ガ"),
    ("gi", "ぎ", "ギ"),
    ("gu", "ぐ", "グ"),
    ("ge", "げ", "ゲ"),
    ("go", "ご", "ゴ"),
    ("za", "ざ", "ザ"),
    ("zi", "じ", "ジ"),
    ("ji", "じ", "ジ"),
    ("zu", "ず", "ズ"),
    ("ze", "ぜ", "ゼ"),
    ("zo", "ぞ", "ゾ"),
    ("da", "だ", "ダ"),
    ("di", "ぢ", "ヂ"),
    ("du", "づ", "ヅ"),
    ("de", "で", "デ"),
    ("do", "ど", "ド"),
    ("ba", "ば", "バ"),
    ("bi", "び", "ビ"),
    ("bu", "ぶ", "ブ"),
    ("be", "べ", "ベ"),
    ("bo", "ぼ", "ボ"),
    ("pa", "ぱ", "パ"),
    ("pi", "ぴ", "ピ"),
    ("pu", "ぷ", "プ"),
    ("pe", "ぺ", "ペ"),
    ("po", "ぽ", "ポ"),
    ("nn", "ん", "ン"),
    ("a", "あ", "ア"),
    ("i", "い", "イ"),
    ("u", "う", "ウ"),
    ("e", "え", "エ"),
    ("o", "お", "オ"),
];

/// 代表的な頻出日本語単語の静的組み込み SKK 辞書エントリ。
static BUILTIN_SKK_ENTRIES: &[(&str, &[&str])] = &[
    ("けんさく", &["検索", "見索"]),
    ("にほん", &["日本", "二本"]),
    ("とうきょう", &["東京"]),
    ("せかい", &["世界"]),
    ("せってい", &["設定"]),
    ("ふぁいる", &["ファイル"]),
    ("ほぞん", &["保存"]),
    ("しゅうりょう", &["終了"]),
    ("さくじょ", &["削除"]),
    ("いどう", &["移動"]),
    ("かいし", &["開始"]),
    ("ぎょう", &["行"]),
    ("もじ", &["文字"]),
    ("がめん", &["画面"]),
    ("へんしゅう", &["編集"]),
    ("かんすう", &["関数"]),
    ("へんすう", &["変数"]),
    ("かた", &["型", "方"]),
    ("てすと", &["テスト"]),
    ("かくにん", &["確認"]),
    ("ぶんかつ", &["分割"]),
    ("さくせい", &["作成"]),
    ("こうしん", &["更新"]),
    ("しゅつりょく", &["出力"]),
    ("にゅうりょく", &["入力"]),
    ("ちかん", &["置換"]),
    ("せつぞく", &["接続"]),
    ("じっこう", &["実行"]),
    ("けっか", &["結果"]),
    ("せいこう", &["成功"]),
    ("しっぱい", &["失敗"]),
    ("じょうたい", &["状態"]),
    ("げんざい", &["現在"]),
    ("してい", &["指定"]),
    ("せんたく", &["選択"]),
    ("さんしょう", &["参照"]),
    ("じょうほう", &["情報"]),
    ("りれき", &["履歴"]),
    ("へんこう", &["変更"]),
    ("ついか", &["追加"]),
    ("ひょうじ", &["表示"]),
    ("ひひょうじ", &["非表示"]),
    ("けいせん", &["罫線"]),
    ("ほご", &["保護"]),
    ("はいらいと", &["ハイライト"]),
    ("もーど", &["モード"]),
    ("こまんど", &["コマンド"]),
    ("うぃんどう", &["ウィンドウ"]),
    ("ばっふぁ", &["バッファ"]),
    ("かーそる", &["カーソル"]),
    ("すくろーる", &["スクロール"]),
    ("じしょ", &["辞書"]),
    ("ことば", &["言葉"]),
    ("かいけつ", &["解決"]),
    ("もんだい", &["問題"]),
    ("きょう", &["今日"]),
    ("あす", &["明日"]),
    ("あした", &["明日"]),
    ("きのう", &["昨日", "機能"]),
    ("ほんじつ", &["本日"]),
    ("かいはつ", &["開発"]),
    ("じっそう", &["実装"]),
    ("こーど", &["コード"]),
    ("そーす", &["ソース"]),
    ("ぷろぐらむ", &["プログラム"]),
    ("えでぃた", &["エディタ"]),
];

/// バイナリ埋め込み標準日本語辞書（独自作成・MIT License 準拠）。
static BUILTIN_MIT_DICT_TEXT: &str = include_str!("dict/builtin_mit_dict.txt");

/// ローマ字日本語検索（Migemo）エンジン。
///
/// ローマ字音節テーブルおよび組み込み辞書を保持し、
/// 入力されたローマ字クエリから正規表現パターンを構築します。
///
/// # Examples
///
/// ```
/// use common_lib::text::migemo::MigemoEngine;
///
/// let engine = MigemoEngine::new();
/// let re = engine.compile_query("nihon").unwrap();
/// assert!(re.is_match("日本"));
/// assert!(re.is_match("にほん"));
/// assert!(re.is_match("ニホン"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct MigemoEngine {
    /// SKK 辞書やカスタム単語辞書（読み（ひらがな） -> 漢字候補リスト）
    dict: HashMap<String, Vec<String>>,
}

impl MigemoEngine {
    /// 内蔵基本辞書（独自 MIT 辞書＋頻出語彙）を展開した [`MigemoEngine`] を生成します。
    pub fn new() -> Self {
        let mut engine = Self::default();
        engine.load_skk_dict_str(BUILTIN_MIT_DICT_TEXT);

        for &(yomi, candidates) in BUILTIN_SKK_ENTRIES {
            let entry = engine.dict.entry(yomi.to_string()).or_default();
            for &c in candidates {
                let cand = c.to_string();
                if !entry.contains(&cand) {
                    entry.push(cand);
                }
            }
        }

        engine
    }

    /// 辞書に単語（ひらがな読み -> 漢字・記号候補）を直接登録します。
    pub fn add_dict_entry(&mut self, yomi: &str, candidate: &str) {
        let entry = self.dict.entry(yomi.to_string()).or_default();
        let cand = candidate.to_string();
        if !entry.contains(&cand) {
            entry.push(cand);
        }
    }

    /// SKK 辞書形式のテキストをパースして登録します。
    ///
    /// 書式: `見出し /候補1/候補2;注釈/`
    pub fn load_skk_dict_str(&mut self, content: &str) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with(";;") || line.is_empty() {
                continue;
            }
            if let Some((yomi, candidates_str)) = line.split_once(' ') {
                let yomi = yomi.trim();
                let candidates: Vec<String> = candidates_str
                    .split('/')
                    .filter_map(|c| {
                        let c = c.trim();
                        if c.is_empty() {
                            None
                        } else {
                            Some(c.split(';').next().unwrap_or(c).to_string())
                        }
                    })
                    .collect();

                if !candidates.is_empty() {
                    let entry = self.dict.entry(yomi.to_string()).or_default();
                    for c in candidates {
                        if !entry.contains(&c) {
                            entry.push(c);
                        }
                    }
                }
            }
        }
    }

    /// 外部の SKK 辞書ファイル（UTF-8 / EUC-JP / Shift_JIS 自動判定対応）を読み込んで登録します。
    ///
    /// # Errors
    /// ファイル読み込みに失敗した場合に [`std::io::Error`] を返します。
    pub fn load_skk_dict_file<P: AsRef<Path>>(&mut self, path: P) -> std::io::Result<()> {
        let bytes = std::fs::read(path)?;
        let text = crate::encoding::to_utf8_lossy(&bytes);
        self.load_skk_dict_str(&text);
        Ok(())
    }

    /// 指定ディレクトリ配下の標準 SKK 辞書ファイル（`SKK-JISYO.L`, `SKK-JISYO.M`, `SKK-JISYO`）を探索してロードします。
    pub fn load_external_dicts_in_dir(&mut self, dir: &Path) {
        for file_name in ["SKK-JISYO.L", "SKK-JISYO.M", "SKK-JISYO"] {
            let path = dir.join(file_name);
            if path.is_file() {
                let _ = self.load_skk_dict_file(&path);
            }
        }
    }

    /// カレントディレクトリおよび指定された追加ディレクトリ群から外部 SKK 辞書を自動探索してロードします。
    pub fn load_standard_external_dicts(&mut self, extra_dirs: &[PathBuf]) {
        let mut candidates = vec![
            PathBuf::from("SKK-JISYO.L"),
            PathBuf::from("SKK-JISYO.M"),
            PathBuf::from("dict/SKK-JISYO.L"),
            PathBuf::from("dict/SKK-JISYO.M"),
        ];
        for dir in extra_dirs {
            candidates.push(dir.join("SKK-JISYO.L"));
            candidates.push(dir.join("SKK-JISYO.M"));
            candidates.push(dir.join("SKK-JISYO"));
        }

        for path in candidates {
            if path.is_file() {
                let _ = self.load_skk_dict_file(&path);
            }
        }
    }

    /// ローマ字クエリから、ひらがな・カタカナ・漢字・記号を統合した検索用正規表現パターンを構築します。
    pub fn query_to_regex_pattern(&self, romaji: &str) -> String {
        let romaji_lower = romaji.to_ascii_lowercase();
        if romaji_lower.is_empty() {
            return String::new();
        }

        let (hiragana, syllables) = self.parse_romaji(&romaji_lower);

        let mut kanji_candidates = Vec::new();
        if let Some(candidates) = self.dict.get(&hiragana) {
            for c in candidates {
                kanji_candidates.push(regex::escape(c));
            }
        }

        if hiragana.chars().count() >= 2 {
            let mut prefix_count = 0;
            for (yomi, candidates) in &self.dict {
                if yomi != &hiragana && yomi.starts_with(&hiragana) {
                    for c in candidates {
                        let escaped = regex::escape(c);
                        if !kanji_candidates.contains(&escaped) {
                            kanji_candidates.push(escaped);
                            prefix_count += 1;
                            if prefix_count >= 30 {
                                break;
                            }
                        }
                    }
                    if prefix_count >= 30 {
                        break;
                    }
                }
            }
        }

        let mut syllable_pattern = String::new();
        for (r, h, k) in &syllables {
            syllable_pattern.push_str(&format!(
                "(?:{}|{}|{})",
                regex::escape(h),
                regex::escape(k),
                regex::escape(r)
            ));
        }

        if kanji_candidates.is_empty() {
            syllable_pattern
        } else {
            format!("(?:{}|{})", kanji_candidates.join("|"), syllable_pattern)
        }
    }

    /// ローマ字クエリからコンパイル済みの正規表現（[`Regex`]）を構築します。
    ///
    /// # Errors
    /// 生成された正規表現パターンのコンパイルに失敗した場合に [`regex::Error`] を返します。
    pub fn compile_query(&self, romaji: &str) -> Result<Regex, regex::Error> {
        let pattern = self.query_to_regex_pattern(romaji);
        Regex::new(&pattern)
    }

    fn parse_romaji(&self, romaji: &str) -> (String, Vec<(String, String, String)>) {
        let mut syllables = Vec::new();
        let mut full_hiragana = String::new();
        let chars: Vec<char> = romaji.chars().collect();
        let mut idx = 0;

        while idx < chars.len() {
            if idx + 1 < chars.len()
                && chars[idx] == chars[idx + 1]
                && chars[idx].is_ascii_alphabetic()
                && !"aiueon".contains(chars[idx])
            {
                syllables.push((chars[idx].to_string(), "っ".to_string(), "ッ".to_string()));
                full_hiragana.push('っ');
                idx += 1;
                continue;
            }

            let mut matched = false;
            for entry in ROMAJI_TABLE {
                let r_len = entry.romaji.len();
                if idx + r_len <= chars.len() {
                    let sub: String = chars[idx..idx + r_len].iter().collect();
                    if sub == entry.romaji {
                        syllables.push((
                            entry.romaji.to_string(),
                            entry.hiragana.to_string(),
                            entry.katakana.to_string(),
                        ));
                        full_hiragana.push_str(entry.hiragana);
                        idx += r_len;
                        matched = true;
                        break;
                    }
                }
            }

            if !matched {
                if chars[idx] == 'n' {
                    syllables.push(("n".to_string(), "ん".to_string(), "ン".to_string()));
                    full_hiragana.push('ん');
                } else {
                    let ch_str = chars[idx].to_string();
                    syllables.push((ch_str.clone(), ch_str.clone(), ch_str));
                    full_hiragana.push(chars[idx]);
                }
                idx += 1;
            }
        }

        (full_hiragana, syllables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migemo_romaji_syllable_matching() {
        let migemo = MigemoEngine::new();
        let regex = migemo.compile_query("nihon").expect("should compile");

        assert!(regex.is_match("これはにほんです"));
        assert!(regex.is_match("これはニホンです"));
        assert!(regex.is_match("this is nihon"));
        assert!(regex.is_match("日本代表"));
        assert!(!regex.is_match("これはとうきょうです"));
    }

    #[test]
    fn test_migemo_sokuon() {
        let migemo = MigemoEngine::new();
        let regex = migemo.compile_query("kettei").expect("should compile");

        assert!(regex.is_match("けってい"));
        assert!(regex.is_match("ケッテイ"));
        assert!(regex.is_match("kettei"));
    }

    #[test]
    fn test_load_skk_dict_string() {
        let mut migemo = MigemoEngine::new();
        let skk_data = ";; SKK-JISYO sample\nけんさく /検索/見索/\nとうきょう /東京/\n";
        migemo.load_skk_dict_str(skk_data);

        let regex = migemo.compile_query("kensaku").expect("should compile");
        assert!(regex.is_match("全文検索エンジン"));
        assert!(regex.is_match("けんさく"));
        assert!(regex.is_match("ケンサク"));
    }

    #[test]
    fn test_migemo_builtin_dictionary_vocabulary() {
        let migemo = MigemoEngine::new();
        let re_kakko = migemo.compile_query("kakko").expect("compile kakko");
        assert!(re_kakko.is_match("括弧で囲む"));
        assert!(re_kakko.is_match("「鉤括弧」"));

        let re_yajirushi = migemo
            .compile_query("yajirushi")
            .expect("compile yajirushi");
        assert!(re_yajirushi.is_match("上↑下↓左←右→"));
    }

    #[test]
    fn test_migemo_regex_metacharacters_escaped() {
        let migemo = MigemoEngine::new();
        let re_paren = migemo.compile_query("test(").expect("should escape paren");
        assert!(re_paren.is_match("test("));
        assert!(!re_paren.is_match("test"));

        let re_dot = migemo.compile_query("a.b").expect("should escape dot");
        assert!(re_dot.is_match("a.b"));
        assert!(!re_dot.is_match("axb"));
    }
}
