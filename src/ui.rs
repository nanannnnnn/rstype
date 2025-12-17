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
        "{}\n\n\n    表示されるひらがなをローマ字で入力してください\n\n\n              [ Enter ] でスタート\n\n              [ Esc ] で終了",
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
        Constraint::Length(3), // ステータス
        Constraint::Length(3), // 問題番号
        Constraint::Length(5), // 日本語問題
        Constraint::Length(3), // ローマ字（入力中）
        Constraint::Min(0),    // 余白
    ])
    .split(inner);

    // ステータス（経過時間、ミス数）
    let elapsed_secs = app.elapsed.as_secs_f32();
    let status = format!(
        "⏱ {:.1}秒  |  ❌ ミス: {}",
        elapsed_secs, app.miss_count
    );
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

    // ローマ字（入力済み部分と未入力部分を色分け）
    let romaji = question.romaji;
    let input_len = app.input.len();

    let typed: String = romaji.chars().take(input_len).collect();
    let remaining: String = romaji.chars().skip(input_len).collect();

    let romaji_line = Line::from(vec![
        Span::styled(typed, Style::default().fg(Color::Green).bold()),
        Span::styled(remaining, Style::default().fg(Color::DarkGray)),
    ]);

    let romaji_paragraph = Paragraph::new(romaji_line).alignment(Alignment::Center);
    romaji_paragraph.render(chunks[3], buf);
}

/// 結果画面を描画
fn render_result(app: &App, area: Rect, buf: &mut Buffer) {
    let block = Block::bordered()
        .title(" 結果 ")
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded);

    let elapsed_secs = app.elapsed.as_secs_f32();
    let total_chars: usize = (0..app.total_questions)
        .map(|i| {
            let idx = app.question_order[i];
            crate::app::QUESTIONS[idx].romaji.len()
        })
        .sum();

    // 1分あたりの文字数（打鍵速度）
    let chars_per_minute = if elapsed_secs > 0.0 {
        (total_chars as f32 / elapsed_secs) * 60.0
    } else {
        0.0
    };

    // 正確率
    let total_keystrokes = total_chars + app.miss_count;
    let accuracy = if total_keystrokes > 0 {
        (total_chars as f32 / total_keystrokes as f32) * 100.0
    } else {
        100.0
    };

    let result_text = format!(
        r#"

    🎉 タイピング完了！ 🎉


    ⏱  タイム:     {:.2} 秒

    ⌨  打鍵速度:   {:.1} 文字/分

    🎯 正確率:     {:.1}%

    ❌ ミスタイプ: {} 回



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
