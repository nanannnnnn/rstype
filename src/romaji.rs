/// ローマ字入力のチャンク分割と判定を行うモジュール

/// チャンク：ひらがな文字列とその入力候補を保持
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    /// 元のひらがな（例: "し", "んか", "っき"）
    pub kana: String,
    /// 入力候補のリスト（例: ["si", "shi", "ci"]）
    pub candidates: Vec<String>,
}

/// 小文字（拗音に使う）
fn is_small_kana(c: char) -> bool {
    matches!(c, 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ')
}

/// 母音かどうか
fn is_vowel_kana(c: char) -> bool {
    matches!(c, 'あ' | 'い' | 'う' | 'え' | 'お' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ')
}

/// な行かどうか
fn is_na_row(c: char) -> bool {
    matches!(c, 'な' | 'に' | 'ぬ' | 'ね' | 'の')
}

/// や行かどうか
fn is_ya_row(c: char) -> bool {
    matches!(c, 'や' | 'ゆ' | 'よ' | 'ゃ' | 'ゅ' | 'ょ')
}

/// 単一かなのローマ字候補を取得
fn get_single_kana_candidates(kana: char) -> Vec<String> {
    match kana {
        // 母音
        'あ' => vec!["a"],
        'い' => vec!["i", "yi"],
        'う' => vec!["u", "wu", "whu"],
        'え' => vec!["e"],
        'お' => vec!["o"],
        // か行
        'か' => vec!["ka", "ca"],
        'き' => vec!["ki"],
        'く' => vec!["ku", "cu", "qu"],
        'け' => vec!["ke"],
        'こ' => vec!["ko", "co"],
        // さ行
        'さ' => vec!["sa"],
        'し' => vec!["si", "shi", "ci"],
        'す' => vec!["su"],
        'せ' => vec!["se", "ce"],
        'そ' => vec!["so"],
        // た行
        'た' => vec!["ta"],
        'ち' => vec!["ti", "chi"],
        'つ' => vec!["tu", "tsu"],
        'て' => vec!["te"],
        'と' => vec!["to"],
        // な行
        'な' => vec!["na"],
        'に' => vec!["ni"],
        'ぬ' => vec!["nu"],
        'ね' => vec!["ne"],
        'の' => vec!["no"],
        // は行
        'は' => vec!["ha"],
        'ひ' => vec!["hi"],
        'ふ' => vec!["hu", "fu"],
        'へ' => vec!["he"],
        'ほ' => vec!["ho"],
        // ま行
        'ま' => vec!["ma"],
        'み' => vec!["mi"],
        'む' => vec!["mu"],
        'め' => vec!["me"],
        'も' => vec!["mo"],
        // や行
        'や' => vec!["ya"],
        'ゆ' => vec!["yu"],
        'よ' => vec!["yo"],
        // ら行
        'ら' => vec!["ra", "la"],
        'り' => vec!["ri", "li"],
        'る' => vec!["ru", "lu"],
        'れ' => vec!["re", "le"],
        'ろ' => vec!["ro", "lo"],
        // わ行
        'わ' => vec!["wa"],
        'を' => vec!["wo"],
        'ん' => vec!["n", "nn", "xn"],
        // 濁音 - が行
        'が' => vec!["ga"],
        'ぎ' => vec!["gi"],
        'ぐ' => vec!["gu"],
        'げ' => vec!["ge"],
        'ご' => vec!["go"],
        // 濁音 - ざ行
        'ざ' => vec!["za"],
        'じ' => vec!["zi", "ji"],
        'ず' => vec!["zu"],
        'ぜ' => vec!["ze"],
        'ぞ' => vec!["zo"],
        // 濁音 - だ行
        'だ' => vec!["da"],
        'ぢ' => vec!["di"],
        'づ' => vec!["du", "dzu"],
        'で' => vec!["de"],
        'ど' => vec!["do"],
        // 濁音 - ば行
        'ば' => vec!["ba"],
        'び' => vec!["bi"],
        'ぶ' => vec!["bu"],
        'べ' => vec!["be"],
        'ぼ' => vec!["bo"],
        // 半濁音 - ぱ行
        'ぱ' => vec!["pa"],
        'ぴ' => vec!["pi"],
        'ぷ' => vec!["pu"],
        'ぺ' => vec!["pe"],
        'ぽ' => vec!["po"],
        // 小文字
        'ぁ' => vec!["xa", "la"],
        'ぃ' => vec!["xi", "li"],
        'ぅ' => vec!["xu", "lu"],
        'ぇ' => vec!["xe", "le"],
        'ぉ' => vec!["xo", "lo"],
        'ゃ' => vec!["xya", "lya"],
        'ゅ' => vec!["xyu", "lyu"],
        'ょ' => vec!["xyo", "lyo"],
        'っ' => vec!["ltu", "ltsu", "xtu", "xtsu"],
        'ゎ' => vec!["xwa", "lwa"],
        // ヴ
        'ゔ' => vec!["vu"],
        // 伸ばし棒
        'ー' => vec!["-"],
        _ => vec![],
    }
    .into_iter()
    .map(String::from)
    .collect()
}

/// 拗音（2文字）のローマ字候補を取得
fn get_youon_candidates(first: char, second: char) -> Option<Vec<String>> {
    let base = match (first, second) {
        // きゃ行
        ('き', 'ゃ') => vec!["kya"],
        ('き', 'ゅ') => vec!["kyu"],
        ('き', 'ょ') => vec!["kyo"],
        // しゃ行
        ('し', 'ゃ') => vec!["sya", "sha"],
        ('し', 'ゅ') => vec!["syu", "shu"],
        ('し', 'ょ') => vec!["syo", "sho"],
        // ちゃ行
        ('ち', 'ゃ') => vec!["tya", "cha", "cya"],
        ('ち', 'ゅ') => vec!["tyu", "chu", "cyu"],
        ('ち', 'ょ') => vec!["tyo", "cho", "cyo"],
        // にゃ行
        ('に', 'ゃ') => vec!["nya"],
        ('に', 'ゅ') => vec!["nyu"],
        ('に', 'ょ') => vec!["nyo"],
        // ひゃ行
        ('ひ', 'ゃ') => vec!["hya"],
        ('ひ', 'ゅ') => vec!["hyu"],
        ('ひ', 'ょ') => vec!["hyo"],
        // みゃ行
        ('み', 'ゃ') => vec!["mya"],
        ('み', 'ゅ') => vec!["myu"],
        ('み', 'ょ') => vec!["myo"],
        // りゃ行
        ('り', 'ゃ') => vec!["rya", "lya"],
        ('り', 'ゅ') => vec!["ryu", "lyu"],
        ('り', 'ょ') => vec!["ryo", "lyo"],
        // ぎゃ行
        ('ぎ', 'ゃ') => vec!["gya"],
        ('ぎ', 'ゅ') => vec!["gyu"],
        ('ぎ', 'ょ') => vec!["gyo"],
        // じゃ行
        ('じ', 'ゃ') => vec!["zya", "ja", "jya"],
        ('じ', 'ゅ') => vec!["zyu", "ju", "jyu"],
        ('じ', 'ょ') => vec!["zyo", "jo", "jyo"],
        // ぢゃ行
        ('ぢ', 'ゃ') => vec!["dya"],
        ('ぢ', 'ゅ') => vec!["dyu"],
        ('ぢ', 'ょ') => vec!["dyo"],
        // びゃ行
        ('び', 'ゃ') => vec!["bya"],
        ('び', 'ゅ') => vec!["byu"],
        ('び', 'ょ') => vec!["byo"],
        // ぴゃ行
        ('ぴ', 'ゃ') => vec!["pya"],
        ('ぴ', 'ゅ') => vec!["pyu"],
        ('ぴ', 'ょ') => vec!["pyo"],
        // ふぁ行など
        ('ふ', 'ぁ') => vec!["fa"],
        ('ふ', 'ぃ') => vec!["fi"],
        ('ふ', 'ぅ') => vec!["fu"],
        ('ふ', 'ぇ') => vec!["fe"],
        ('ふ', 'ぉ') => vec!["fo"],
        // てぃ、でぃなど
        ('て', 'ぃ') => vec!["thi"],
        ('で', 'ぃ') => vec!["dhi"],
        ('て', 'ゅ') => vec!["thu"],
        ('で', 'ゅ') => vec!["dhu"],
        // うぃ、うぇなど
        ('う', 'ぃ') => vec!["wi", "whi"],
        ('う', 'ぇ') => vec!["we", "whe"],
        ('う', 'ぉ') => vec!["who"],
        _ => return None,
    };

    // 分解入力も追加（例: しゃ → si + xya, shi + lya など）
    let first_candidates = get_single_kana_candidates(first);
    let second_candidates = get_single_kana_candidates(second);

    let mut all: Vec<String> = base.into_iter().map(String::from).collect();

    for f in &first_candidates {
        for s in &second_candidates {
            let combined = format!("{}{}", f, s);
            if !all.contains(&combined) {
                all.push(combined);
            }
        }
    }

    Some(all)
}

/// 「ん」+ 次の文字の候補を取得
fn get_nn_chunk_candidates(next_kana: &str) -> Vec<String> {
    let next_candidates = get_chunk_candidates_for_kana(next_kana);
    let mut result = Vec::new();

    // 次の文字が母音・な行・や行・「ん」かどうか
    let first_char = next_kana.chars().next();
    let is_na_row_next = first_char.map_or(false, is_na_row);
    let is_ya_row_next = first_char.map_or(false, is_ya_row);
    let is_vowel_next = first_char.map_or(false, is_vowel_kana);
    let is_n_next = first_char == Some('ん');

    // xn + 次の文字 (常に可能)
    for nc in &next_candidates {
        result.push(format!("xn{}", nc));
    }

    if is_na_row_next {
        // な行の場合: 「んな」→「nna」（nが1つで「ん」、次のnで「な」の子音）
        // 次の候補はna, ni, nu, ne, noなど
        for nc in &next_candidates {
            // n + na = nna (「ん」+「な」)
            result.push(format!("n{}", nc));
        }
    } else if is_ya_row_next || is_vowel_next || is_n_next {
        // 母音・や行・「ん」の場合: nn必須
        for nc in &next_candidates {
            result.push(format!("nn{}", nc));
        }
    } else {
        // その他の子音: n一つでもnn両方OK
        for nc in &next_candidates {
            result.push(format!("nn{}", nc));
            let single_n = format!("n{}", nc);
            if !result.contains(&single_n) {
                result.push(single_n);
            }
        }
    }

    result
}

/// 「っ」+ 次の文字の候補を取得
fn get_small_tsu_chunk_candidates(next_kana: &str) -> Vec<String> {
    let next_candidates = get_chunk_candidates_for_kana(next_kana);
    let mut result = Vec::new();

    // ltu/xtu/ltsu/xtsu + 次の文字
    let tsu_prefixes = ["ltu", "xtu", "ltsu", "xtsu"];
    for prefix in tsu_prefixes {
        for nc in &next_candidates {
            result.push(format!("{}{}", prefix, nc));
        }
    }

    // 子音重ねが可能かチェック
    // な行の場合は不可（nnaは「んな」と区別できない）
    let first_char = next_kana.chars().next();
    let can_double = first_char.map_or(false, |c| !is_na_row(c));

    if can_double {
        for nc in &next_candidates {
            if let Some(first_consonant) = nc.chars().next() {
                if first_consonant.is_ascii_alphabetic() && !"aiueon".contains(first_consonant) {
                    let doubled = format!("{}{}", first_consonant, nc);
                    if !result.contains(&doubled) {
                        result.push(doubled);
                    }
                }
            }
        }
    }

    result
}

/// 連続する「っ」の候補を取得
fn get_multiple_small_tsu_candidates(tsu_count: usize, next_kana: &str) -> Vec<String> {
    if tsu_count == 0 {
        return get_chunk_candidates_for_kana(next_kana);
    }

    let next_candidates = if tsu_count == 1 {
        get_chunk_candidates_for_kana(next_kana)
    } else {
        get_multiple_small_tsu_candidates(tsu_count - 1, next_kana)
    };

    let mut result = Vec::new();

    // ltu/xtu/ltsu/xtsu + 残り
    let tsu_prefixes = ["ltu", "xtu", "ltsu", "xtsu"];
    for prefix in tsu_prefixes {
        for nc in &next_candidates {
            result.push(format!("{}{}", prefix, nc));
        }
    }

    // 子音重ねは最初の1つだけ適用可能なので、ここでは追加しない
    // （連続っの場合は基本的にltu系を使う）

    result
}

/// 単独かなまたは拗音の候補を取得
fn get_chunk_candidates_for_kana(kana: &str) -> Vec<String> {
    let chars: Vec<char> = kana.chars().collect();

    if chars.is_empty() {
        return vec![];
    }

    if chars.len() == 1 {
        return get_single_kana_candidates(chars[0]);
    }

    if chars.len() == 2 && is_small_kana(chars[1]) {
        if let Some(candidates) = get_youon_candidates(chars[0], chars[1]) {
            return candidates;
        }
    }

    // フォールバック: 各文字の候補を連結
    let mut result = vec![String::new()];
    for c in chars {
        let c_candidates = get_single_kana_candidates(c);
        let mut new_result = Vec::new();
        for existing in &result {
            for cc in &c_candidates {
                new_result.push(format!("{}{}", existing, cc));
            }
        }
        result = new_result;
    }
    result
}

/// ひらがな文字列をチャンクに分割する
pub fn parse_to_chunks(hiragana: &str) -> Vec<Chunk> {
    let chars: Vec<char> = hiragana.chars().collect();
    let mut chunks = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if c == 'ん' {
            // 「ん」の処理
            if i + 1 < chars.len() {
                let next = chars[i + 1];
                if next == 'ん' {
                    // 「んん」の場合
                    let kana = "んん".to_string();
                    // 「んん」は「ん」+「ん」なので、nn + n系の組み合わせ
                    let candidates = vec![
                        "nnn".to_string(),
                        "nnnn".to_string(),
                        "nnxn".to_string(),
                        "xnnn".to_string(),
                        "xnxn".to_string(),
                    ];
                    chunks.push(Chunk { kana, candidates });
                    i += 2;
                } else {
                    // 「ん」+ 次の文字を結合
                    // 次が拗音かチェック
                    let (next_kana, skip) = if i + 2 < chars.len() && is_small_kana(chars[i + 2]) {
                        (format!("{}{}", next, chars[i + 2]), 3)
                    } else {
                        (next.to_string(), 2)
                    };

                    let kana = format!("ん{}", next_kana);
                    let candidates = get_nn_chunk_candidates(&next_kana);
                    chunks.push(Chunk { kana, candidates });
                    i += skip;
                }
            } else {
                // 文末の「ん」
                let kana = "ん".to_string();
                let candidates = vec!["n".to_string(), "nn".to_string(), "xn".to_string()];
                chunks.push(Chunk { kana, candidates });
                i += 1;
            }
        } else if c == 'っ' {
            // 「っ」の処理
            // 連続する「っ」をカウント
            let mut tsu_count = 1;
            while i + tsu_count < chars.len() && chars[i + tsu_count] == 'っ' {
                tsu_count += 1;
            }

            if i + tsu_count < chars.len() {
                let next_start = i + tsu_count;
                let next = chars[next_start];

                // 次が拗音かチェック
                let (next_kana, total_skip) =
                    if next_start + 1 < chars.len() && is_small_kana(chars[next_start + 1]) {
                        (
                            format!("{}{}", next, chars[next_start + 1]),
                            tsu_count + 2,
                        )
                    } else {
                        (next.to_string(), tsu_count + 1)
                    };

                let kana = format!("{}{}", "っ".repeat(tsu_count), next_kana);
                let candidates = if tsu_count == 1 {
                    get_small_tsu_chunk_candidates(&next_kana)
                } else {
                    get_multiple_small_tsu_candidates(tsu_count, &next_kana)
                };
                chunks.push(Chunk { kana, candidates });
                i += total_skip;
            } else {
                // 文末の「っ」（単独または連続）
                let kana = "っ".repeat(tsu_count);
                let mut candidates = Vec::new();
                // 各っをltu/xtuなどで入力
                let tsu_options = ["ltu", "xtu", "ltsu", "xtsu"];
                // 簡略化: 単独っの候補のみ
                if tsu_count == 1 {
                    candidates = tsu_options.iter().map(|s| s.to_string()).collect();
                } else {
                    // 連続っ: 各組み合わせ（簡略化）
                    for opt in tsu_options {
                        candidates.push(opt.repeat(tsu_count));
                    }
                }
                chunks.push(Chunk { kana, candidates });
                i += tsu_count;
            }
        } else if i + 1 < chars.len() && is_small_kana(chars[i + 1]) {
            // 拗音
            let kana = format!("{}{}", c, chars[i + 1]);
            let candidates =
                get_youon_candidates(c, chars[i + 1]).unwrap_or_else(|| get_chunk_candidates_for_kana(&kana));
            chunks.push(Chunk { kana, candidates });
            i += 2;
        } else {
            // 通常の1文字
            let kana = c.to_string();
            let candidates = get_single_kana_candidates(c);
            chunks.push(Chunk { kana, candidates });
            i += 1;
        }
    }

    chunks
}

/// 入力判定の状態
#[derive(Debug, Clone)]
pub struct TypingState {
    /// チャンクのリスト
    pub chunks: Vec<Chunk>,
    /// 現在のチャンクインデックス
    pub current_chunk: usize,
    /// 現在のチャンクへの入力
    pub current_input: String,
}

impl TypingState {
    pub fn new(hiragana: &str) -> Self {
        Self {
            chunks: parse_to_chunks(hiragana),
            current_chunk: 0,
            current_input: String::new(),
        }
    }

    /// 1文字入力して判定する
    /// 戻り値: Ok(true) = 正しい入力で継続, Ok(false) = チャンク完了, Err = ミス
    pub fn input(&mut self, c: char) -> Result<bool, ()> {
        if self.current_chunk >= self.chunks.len() {
            return Err(());
        }

        let chunk = &self.chunks[self.current_chunk];
        let new_input = format!("{}{}", self.current_input, c);

        // 新しい入力が候補のいずれかのprefixに一致するかチェック
        let mut has_prefix_match = false;
        let mut has_exact_match = false;
        let mut has_longer_candidate = false;

        for candidate in &chunk.candidates {
            if candidate == &new_input {
                has_exact_match = true;
                has_prefix_match = true;
            } else if candidate.starts_with(&new_input) {
                has_prefix_match = true;
                has_longer_candidate = true;
            }
        }

        if !has_prefix_match {
            return Err(());
        }

        self.current_input = new_input;

        // 完全一致があっても、より長い候補がある場合は継続
        // (例: "n"で完全一致だが"nn"も有効な場合)
        if has_exact_match && !has_longer_candidate {
            // チャンク完了、次へ
            self.current_chunk += 1;
            self.current_input.clear();
            Ok(false)
        } else {
            // 継続
            Ok(true)
        }
    }

    /// 全て入力完了したか
    pub fn is_complete(&self) -> bool {
        self.current_chunk >= self.chunks.len()
    }

    /// 現在のチャンクのかな文字を取得
    pub fn current_kana(&self) -> Option<&str> {
        self.chunks
            .get(self.current_chunk)
            .map(|c| c.kana.as_str())
    }

    /// 現在のチャンクの残りの入力候補（最短のもの）を取得
    pub fn remaining_romaji(&self) -> Option<String> {
        let chunk = self.chunks.get(self.current_chunk)?;

        // 現在の入力にマッチする候補を絞り込み
        let matching: Vec<&String> = chunk
            .candidates
            .iter()
            .filter(|c| c.starts_with(&self.current_input))
            .collect();

        // 最短の候補を選択
        let shortest = matching.iter().min_by_key(|c| c.len())?;

        // 現在の入力以降の部分を返す
        Some(shortest[self.current_input.len()..].to_string())
    }

    /// 現在の入力で確定して次のチャンクへ進む
    /// 「n」で「ん」を確定させる場合などに使用
    pub fn confirm_current(&mut self) {
        if self.current_chunk < self.chunks.len() {
            let chunk = &self.chunks[self.current_chunk];
            // 現在の入力が候補のいずれかに完全一致するか確認
            if chunk.candidates.contains(&self.current_input) {
                self.current_chunk += 1;
                self.current_input.clear();
            }
        }
    }

    /// 現在の入力が有効な完了状態かどうか
    pub fn can_confirm(&self) -> bool {
        if let Some(chunk) = self.chunks.get(self.current_chunk) {
            chunk.candidates.contains(&self.current_input)
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===========================================
    // チャンク分割のテスト
    // ===========================================

    mod chunk_parsing {
        use super::*;

        #[test]
        fn test_single_characters() {
            // 単純な文字列：各文字が独立したチャンク
            let chunks = parse_to_chunks("あいう");
            assert_eq!(chunks.len(), 3);
            assert_eq!(chunks[0].kana, "あ");
            assert_eq!(chunks[1].kana, "い");
            assert_eq!(chunks[2].kana, "う");
        }

        #[test]
        fn test_basic_consonants() {
            // 子音を含む基本的な文字
            let chunks = parse_to_chunks("かきく");
            assert_eq!(chunks.len(), 3);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "き");
            assert_eq!(chunks[2].kana, "く");
        }

        #[test]
        fn test_youon_contracted_sounds() {
            // 拗音（しゃ、ちゅ、etc）は2文字で1チャンク
            let chunks = parse_to_chunks("しゃちゅきょ");
            assert_eq!(chunks.len(), 3);
            assert_eq!(chunks[0].kana, "しゃ");
            assert_eq!(chunks[1].kana, "ちゅ");
            assert_eq!(chunks[2].kana, "きょ");
        }

        #[test]
        fn test_nn_before_vowel() {
            // 「ん」+ 母音 → 結合チャンク（nn必須）
            let chunks = parse_to_chunks("かんあ");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "んあ");
        }

        #[test]
        fn test_nn_before_consonant() {
            // 「ん」+ 子音 → 結合チャンク（n可）
            let chunks = parse_to_chunks("かんか");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "んか");
        }

        #[test]
        fn test_nn_before_na_row() {
            // 「ん」+ な行 → 結合チャンク（nn必須）
            let chunks = parse_to_chunks("かんな");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "んな");
        }

        #[test]
        fn test_nn_before_ya_row() {
            // 「ん」+ や行 → 結合チャンク（nn必須）
            let chunks = parse_to_chunks("かんや");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "んや");
        }

        #[test]
        fn test_nn_at_end() {
            // 文末の「ん」は単独チャンク
            let chunks = parse_to_chunks("かん");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "ん");
        }

        #[test]
        fn test_small_tsu_before_consonant() {
            // 「っ」+ 子音 → 結合チャンク（子音重ね可）
            let chunks = parse_to_chunks("かっか");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "っか");
        }

        #[test]
        fn test_small_tsu_before_na_row() {
            // 「っ」+ な行 → 結合チャンク（重ね不可）
            let chunks = parse_to_chunks("いっぬ");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "い");
            assert_eq!(chunks[1].kana, "っぬ");
        }

        #[test]
        fn test_small_tsu_with_youon() {
            // 「っ」+ 拗音 → 3文字で1チャンク
            let chunks = parse_to_chunks("かっしゃ");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "か");
            assert_eq!(chunks[1].kana, "っしゃ");
        }

        #[test]
        fn test_small_tsu_at_end() {
            // 文末の「っ」は単独チャンク（稀だが対応）
            let chunks = parse_to_chunks("あっ");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "あ");
            assert_eq!(chunks[1].kana, "っ");
        }

        #[test]
        fn test_consecutive_nn() {
            // 連続する「ん」
            let chunks = parse_to_chunks("んんん");
            // 「んん」+「ん」に分割
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "んん");
            assert_eq!(chunks[1].kana, "ん");
        }

        #[test]
        fn test_consecutive_small_tsu() {
            // 連続する「っ」
            let chunks = parse_to_chunks("あっっか");
            assert_eq!(chunks.len(), 2);
            assert_eq!(chunks[0].kana, "あ");
            assert_eq!(chunks[1].kana, "っっか");
        }

        #[test]
        fn test_mixed_complex() {
            // 複合的なケース：「こんにちは」
            let chunks = parse_to_chunks("こんにちは");
            assert_eq!(chunks.len(), 4);
            assert_eq!(chunks[0].kana, "こ");
            assert_eq!(chunks[1].kana, "んに");
            assert_eq!(chunks[2].kana, "ち");
            assert_eq!(chunks[3].kana, "は");
        }

        #[test]
        fn test_gakkou() {
            // 「がっこう」
            let chunks = parse_to_chunks("がっこう");
            assert_eq!(chunks.len(), 3);
            assert_eq!(chunks[0].kana, "が");
            assert_eq!(chunks[1].kana, "っこ");
            assert_eq!(chunks[2].kana, "う");
        }

        #[test]
        fn test_prolonged_sound_mark() {
            // 伸ばし棒「ー」
            let chunks = parse_to_chunks("きーぼーど");
            assert_eq!(chunks.len(), 5);
            assert_eq!(chunks[0].kana, "き");
            assert_eq!(chunks[1].kana, "ー");
            assert_eq!(chunks[2].kana, "ぼ");
            assert_eq!(chunks[3].kana, "ー");
            assert_eq!(chunks[4].kana, "ど");
        }
    }

    // ===========================================
    // 入力候補のテスト
    // ===========================================

    mod candidates {
        use super::*;

        #[test]
        fn test_vowel_candidates() {
            let chunks = parse_to_chunks("あ");
            assert_eq!(chunks[0].candidates, vec!["a"]);
        }

        #[test]
        fn test_ka_candidates() {
            let chunks = parse_to_chunks("か");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"ka".to_string()));
            assert!(candidates.contains(&"ca".to_string()));
        }

        #[test]
        fn test_si_candidates() {
            let chunks = parse_to_chunks("し");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"si".to_string()));
            assert!(candidates.contains(&"shi".to_string()));
            assert!(candidates.contains(&"ci".to_string()));
        }

        #[test]
        fn test_ti_candidates() {
            let chunks = parse_to_chunks("ち");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"ti".to_string()));
            assert!(candidates.contains(&"chi".to_string()));
        }

        #[test]
        fn test_tu_candidates() {
            let chunks = parse_to_chunks("つ");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"tu".to_string()));
            assert!(candidates.contains(&"tsu".to_string()));
        }

        #[test]
        fn test_hu_candidates() {
            let chunks = parse_to_chunks("ふ");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"hu".to_string()));
            assert!(candidates.contains(&"fu".to_string()));
        }

        #[test]
        fn test_prolonged_sound_mark_candidates() {
            // 伸ばし棒の候補
            let chunks = parse_to_chunks("ー");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"-".to_string()));
        }

        #[test]
        fn test_sha_candidates() {
            // 拗音の候補
            let chunks = parse_to_chunks("しゃ");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"sya".to_string()));
            assert!(candidates.contains(&"sha".to_string()));
            // 分解入力も可能
            assert!(
                candidates.contains(&"sixya".to_string())
                    || candidates.contains(&"shilya".to_string())
                    || candidates.iter().any(|c| c.starts_with("si") && c.contains("ya"))
            );
        }

        #[test]
        fn test_nn_at_end_candidates() {
            // 文末「ん」
            let chunks = parse_to_chunks("ん");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"nn".to_string()));
            assert!(candidates.contains(&"xn".to_string()));
            // 文末なのでnだけでもOK
            assert!(candidates.contains(&"n".to_string()));
        }

        #[test]
        fn test_nn_before_ka_candidates() {
            // 「んか」→ n一つでOK
            let chunks = parse_to_chunks("んか");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"nka".to_string()));
            assert!(candidates.contains(&"nnka".to_string()));
            assert!(candidates.contains(&"nca".to_string()));
        }

        #[test]
        fn test_nn_before_na_candidates() {
            // 「んな」→ nn必須
            let chunks = parse_to_chunks("んな");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"nna".to_string()));
            // nna は含むが、naだけでは「な」になってしまうので不可
            assert!(!candidates.contains(&"na".to_string()));
        }

        #[test]
        fn test_nn_before_a_candidates() {
            // 「んあ」→ nn必須
            let chunks = parse_to_chunks("んあ");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"nna".to_string()));
            assert!(candidates.contains(&"xna".to_string()));
            // naだけでは「な」になるので不可
            assert!(!candidates.contains(&"na".to_string()));
        }

        #[test]
        fn test_small_tsu_ka_candidates() {
            // 「っか」→ 子音重ね可
            let chunks = parse_to_chunks("っか");
            let candidates = &chunks[0].candidates;
            assert!(candidates.contains(&"kka".to_string()));
            assert!(candidates.contains(&"cca".to_string()));
            assert!(
                candidates.contains(&"ltuka".to_string())
                    || candidates.contains(&"xtuka".to_string())
                    || candidates.iter().any(|c| c.ends_with("ka") && c.len() > 3)
            );
        }

        #[test]
        fn test_small_tsu_na_candidates() {
            // 「っな」→ 子音重ねは不可（nnaは「んな」になる）
            let chunks = parse_to_chunks("っな");
            let candidates = &chunks[0].candidates;
            // nna は含まない（「んな」と区別できない）
            assert!(!candidates.contains(&"nna".to_string()));
            // ltu/xtu + na のパターンのみ
            assert!(candidates.iter().any(|c| c.contains("tu") || c.contains("tsu")));
        }

        #[test]
        fn test_small_tsu_alone_candidates() {
            // 単独「っ」
            let chunks = parse_to_chunks("っ");
            let candidates = &chunks[0].candidates;
            assert!(
                candidates.contains(&"ltu".to_string()) || candidates.contains(&"xtu".to_string())
            );
            assert!(
                candidates.contains(&"ltsu".to_string())
                    || candidates.contains(&"xtsu".to_string())
            );
        }
    }

    // ===========================================
    // 入力判定のテスト
    // ===========================================

    mod typing_judgment {
        use super::*;

        #[test]
        fn test_simple_input() {
            let mut state = TypingState::new("あ");
            assert_eq!(state.input('a'), Ok(false)); // チャンク完了
            assert!(state.is_complete());
        }

        #[test]
        fn test_ka_input() {
            let mut state = TypingState::new("か");
            assert_eq!(state.input('k'), Ok(true)); // 継続
            assert_eq!(state.input('a'), Ok(false)); // 完了
            assert!(state.is_complete());
        }

        #[test]
        fn test_ka_with_c() {
            // 「か」をcaで入力
            let mut state = TypingState::new("か");
            assert_eq!(state.input('c'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_shi_with_si() {
            let mut state = TypingState::new("し");
            assert_eq!(state.input('s'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_shi_with_shi() {
            let mut state = TypingState::new("し");
            assert_eq!(state.input('s'), Ok(true));
            assert_eq!(state.input('h'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_miss_input() {
            let mut state = TypingState::new("あ");
            assert_eq!(state.input('k'), Err(())); // ミス
            assert!(!state.is_complete()); // 完了していない
        }

        #[test]
        fn test_multi_chunk_input() {
            // 「かき」
            let mut state = TypingState::new("かき");
            // 「か」
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            // 「き」
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_nn_at_end_with_single_n() {
            // 文末「ん」はnだけでOKだが、nnも有効なので継続状態
            // 次にnでない文字が来たらミスになるが、その時点でnで確定させる必要がある
            // このテストでは、n入力後に完了を確認するため、confirm_currentを呼ぶ
            let mut state = TypingState::new("ん");
            assert_eq!(state.input('n'), Ok(true)); // まだ継続（nnの可能性あり）
            // nで確定させたい場合はconfirmを呼ぶ
            state.confirm_current();
            assert!(state.is_complete());
        }

        #[test]
        fn test_nn_at_end_with_double_n() {
            // 文末「ん」をnnで入力
            let mut state = TypingState::new("ん");
            assert_eq!(state.input('n'), Ok(true)); // まだnnの可能性
            assert_eq!(state.input('n'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_nka_with_single_n() {
            // 「んか」をnkaで入力
            let mut state = TypingState::new("んか");
            assert_eq!(state.input('n'), Ok(true));
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_nna_chunk() {
            // 「んな」をnnaで入力
            let mut state = TypingState::new("んな");
            assert_eq!(state.input('n'), Ok(true));
            assert_eq!(state.input('n'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_small_tsu_with_double_consonant() {
            // 「っか」をkkaで入力
            let mut state = TypingState::new("っか");
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_small_tsu_with_ltu() {
            // 「っか」をltuka で入力
            let mut state = TypingState::new("っか");
            assert_eq!(state.input('l'), Ok(true));
            assert_eq!(state.input('t'), Ok(true));
            assert_eq!(state.input('u'), Ok(true));
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));
            assert!(state.is_complete());
        }

        #[test]
        fn test_konnichiha() {
            // 「こんにちは」
            let mut state = TypingState::new("こんにちは");

            // 「こ」
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('o'), Ok(false));

            // 「んに」
            assert_eq!(state.input('n'), Ok(true));
            assert_eq!(state.input('n'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));

            // 「ち」
            assert_eq!(state.input('t'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));

            // 「は」
            assert_eq!(state.input('h'), Ok(true));
            assert_eq!(state.input('a'), Ok(false));

            assert!(state.is_complete());
        }

        #[test]
        fn test_switch_candidate_midway() {
            // 途中で候補が切り替わる：「し」をsと打ってからhiで続ける
            let mut state = TypingState::new("し");
            assert_eq!(state.input('s'), Ok(true)); // si, shi 両方有効
            assert_eq!(state.input('h'), Ok(true)); // shi のみ有効に
            assert_eq!(state.input('i'), Ok(false)); // 完了
            assert!(state.is_complete());
        }

        #[test]
        fn test_keyboard_with_prolonged_mark() {
            // 「きーぼーど」をki-bo-doで入力
            let mut state = TypingState::new("きーぼーど");

            // 「き」
            assert_eq!(state.input('k'), Ok(true));
            assert_eq!(state.input('i'), Ok(false));

            // 「ー」
            assert_eq!(state.input('-'), Ok(false));

            // 「ぼ」
            assert_eq!(state.input('b'), Ok(true));
            assert_eq!(state.input('o'), Ok(false));

            // 「ー」
            assert_eq!(state.input('-'), Ok(false));

            // 「ど」
            assert_eq!(state.input('d'), Ok(true));
            assert_eq!(state.input('o'), Ok(false));

            assert!(state.is_complete());
        }

        #[test]
        fn test_remaining_romaji() {
            let mut state = TypingState::new("し");
            // 最短候補を表示
            let remaining = state.remaining_romaji();
            assert!(remaining.is_some());
            let r = remaining.unwrap();
            assert!(r == "si" || r == "ci");

            state.input('s').unwrap();
            let remaining = state.remaining_romaji();
            // sを入力後は i が残り
            assert_eq!(remaining, Some("i".to_string()));
        }
    }
}
