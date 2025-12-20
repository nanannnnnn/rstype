use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::app::{App, GameState};

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.game_state {
            GameState::Title => render_title(area, buf),
            GameState::Playing => render_playing(self, area, buf),
            GameState::Result => render_result(self, area, buf),
        }
    }
}

/// タイトル画面を描画
fn render_title(area: Rect, buf: &mut Buffer) {
    let block = Block::bordered()
        .title(" rstype - 日本語タイピングゲーム ")
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded);

    let title_art = r#"
                 _
  _ __ ___  ___ | |_  _   _  _ __    ___
 | '__// __|__  | __|| | | || '_ \  / _ \
 | |   \__ \   || |_ | |_| || |_) ||  __/
 |_|   |___/    \__| \__, || .__/  \___|
                     |___/ |_|
"#;

    let text = format!(
        "{}\n\n\n    表示される日本語をローマ字で入力してください\n\n    複数の入力方法に対応（し→si/shi/ci など）\n\n\n              [ Enter ] でスタート\n\n              [ Esc ] で終了",
        title_art
    );

    let paragraph = Paragraph::new(text)
        .block(block)
        .fg(Color::Cyan)
        .alignment(Alignment::Center);

    paragraph.render(area, buf);
}

/// プレイ画面を描画
fn render_playing(app: &App, area: Rect, buf: &mut Buffer) {
    let block = Block::bordered()
        .title(" rstype ")
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    block.render(area, buf);

    // レイアウトを分割
    let chunks = Layout::vertical([
        Constraint::Length(2), // ステータス
        Constraint::Length(2), // 問題番号
        Constraint::Length(3), // 日本語問題
        Constraint::Length(2), // ひらがな（チャンク色分け）
        Constraint::Length(2), // ローマ字（入力中）
        Constraint::Min(0),    // 余白
    ])
    .split(inner);

    // ステータス（経過時間、ミス数）
    let elapsed_secs = app.elapsed.as_secs_f32();
    let status = format!("  {:.1}秒  |  ミス: {}", elapsed_secs, app.miss_count);
    let status_paragraph = Paragraph::new(status)
        .alignment(Alignment::Center)
        .fg(Color::Gray);
    status_paragraph.render(chunks[0], buf);

    // 問題番号
    let progress = format!(
        "問題 {} / {}",
        app.current_question + 1,
        app.total_questions
    );
    let progress_paragraph = Paragraph::new(progress)
        .alignment(Alignment::Center)
        .fg(Color::Yellow)
        .bold();
    progress_paragraph.render(chunks[1], buf);

    // 日本語の問題
    let question = app.current_question_data();
    let japanese_paragraph = Paragraph::new(question.japanese)
        .alignment(Alignment::Center)
        .fg(Color::White)
        .bold()
        .style(Style::default().add_modifier(Modifier::BOLD));
    japanese_paragraph.render(chunks[2], buf);

    // ひらがな（チャンク色分け）
    if let Some(ref typing_state) = app.typing_state {
        let mut spans = Vec::new();

        for (i, chunk) in typing_state.chunks.iter().enumerate() {
            let style = if i < typing_state.current_chunk {
                // 完了したチャンク
                Style::default().fg(Color::Green)
            } else if i == typing_state.current_chunk {
                // 現在のチャンク
                Style::default().fg(Color::Yellow).bold()
            } else {
                // 未入力のチャンク
                Style::default().fg(Color::DarkGray)
            };
            spans.push(Span::styled(&chunk.kana, style));
        }

        let hiragana_line = Line::from(spans);
        let hiragana_paragraph = Paragraph::new(hiragana_line).alignment(Alignment::Center);
        hiragana_paragraph.render(chunks[3], buf);
    }

    // ローマ字（完了分 + 入力済み + 残り）
    if let Some(ref typing_state) = app.typing_state {
        let mut spans = Vec::new();

        // 完了したチャンクのローマ字（薄く表示）
        for i in 0..typing_state.current_chunk {
            let chunk = &typing_state.chunks[i];
            if let Some(shortest) = chunk.candidates.iter().min_by_key(|c| c.len()) {
                spans.push(Span::styled(shortest, Style::default().fg(Color::DarkGray)));
            }
        }

        // 現在のチャンクの入力済み部分
        spans.push(Span::styled(
            &typing_state.current_input,
            Style::default().fg(Color::Green).bold(),
        ));

        // 残りの部分（最短候補）
        if let Some(remaining) = typing_state.remaining_romaji() {
            spans.push(Span::styled(remaining, Style::default().fg(Color::Gray)));
        }

        // 次のチャンク以降の最短候補も表示
        for i in (typing_state.current_chunk + 1)..typing_state.chunks.len() {
            let chunk = &typing_state.chunks[i];
            // 最短の候補を取得
            if let Some(shortest) = chunk.candidates.iter().min_by_key(|c| c.len()) {
                spans.push(Span::styled(shortest, Style::default().fg(Color::Gray)));
            }
        }

        let romaji_line = Line::from(spans);
        let romaji_paragraph = Paragraph::new(romaji_line).alignment(Alignment::Center);
        romaji_paragraph.render(chunks[4], buf);
    }
}

/// 結果画面を描画
fn render_result(app: &App, area: Rect, buf: &mut Buffer) {
    let block = Block::bordered()
        .title(" 結果 ")
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded);

    let elapsed_secs = app.elapsed.as_secs_f32();

    // 1分あたりの文字数（打鍵速度）
    let chars_per_minute = if elapsed_secs > 0.0 {
        (app.total_keystrokes as f32 / elapsed_secs) * 60.0
    } else {
        0.0
    };

    // 正確率
    let total_attempts = app.total_keystrokes + app.miss_count;
    let accuracy = if total_attempts > 0 {
        (app.total_keystrokes as f32 / total_attempts as f32) * 100.0
    } else {
        100.0
    };

    let result_text = format!(
        r#"

    タイピング完了！


    タイム:       {:.2} 秒

    打鍵速度:     {:.1} 打/分

    正確率:       {:.1}%

    ミスタイプ:   {} 回



    [ Enter ] でタイトルに戻る
"#,
        elapsed_secs, chars_per_minute, accuracy, app.miss_count
    );

    let paragraph = Paragraph::new(result_text)
        .block(block)
        .fg(Color::Cyan)
        .alignment(Alignment::Center);

    paragraph.render(area, buf);
}
