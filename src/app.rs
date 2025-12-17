use crate::event::{AppEvent, Event, EventHandler};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use std::time::{Duration, Instant};

/// 問題データ（日本語テキストとローマ字）
pub struct Question {
    pub japanese: &'static str,
    pub romaji: &'static str,
}

/// 問題リスト
pub const QUESTIONS: &[Question] = &[
    Question { japanese: "こんにちは", romaji: "konnichiha" },
    Question { japanese: "ありがとう", romaji: "arigatou" },
    Question { japanese: "さようなら", romaji: "sayounara" },
    Question { japanese: "おはよう", romaji: "ohayou" },
    Question { japanese: "すみません", romaji: "sumimasen" },
    Question { japanese: "たいぴんぐ", romaji: "taipingu" },
    Question { japanese: "ぷろぐらむ", romaji: "puroguramu" },
    Question { japanese: "きーぼーど", romaji: "ki-bo-do" },
    Question { japanese: "れんしゅう", romaji: "renshuu" },
    Question { japanese: "がんばって", romaji: "ganbatte" },
    Question { japanese: "たのしい", romaji: "tanoshii" },
    Question { japanese: "むずかしい", romaji: "muzukashii" },
    Question { japanese: "やさしい", romaji: "yasashii" },
    Question { japanese: "うつくしい", romaji: "utsukushii" },
    Question { japanese: "しあわせ", romaji: "shiawase" },
];

/// ゲームの状態
#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    /// タイトル画面
    Title,
    /// プレイ中
    Playing,
    /// 結果画面
    Result,
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Event handler.
    pub events: EventHandler,
    /// ゲーム状態
    pub game_state: GameState,
    /// 現在の問題インデックス
    pub current_question: usize,
    /// ユーザーの入力
    pub input: String,
    /// 正解数
    pub correct_count: usize,
    /// ミスタイプ数
    pub miss_count: usize,
    /// ゲーム開始時刻
    pub start_time: Option<Instant>,
    /// 経過時間
    pub elapsed: Duration,
    /// 問題の順序（シャッフル用）
    pub question_order: Vec<usize>,
    /// 総問題数
    pub total_questions: usize,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            events: EventHandler::new(),
            game_state: GameState::Title,
            current_question: 0,
            input: String::new(),
            correct_count: 0,
            miss_count: 0,
            start_time: None,
            elapsed: Duration::ZERO,
            question_order: (0..QUESTIONS.len()).collect(),
            total_questions: 5,
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event)
                    if key_event.kind == crossterm::event::KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::Quit => self.quit(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        // Ctrl+C または Esc で終了（どの画面でも）
        if key_event.code == KeyCode::Esc
            || (key_event.code == KeyCode::Char('c') && key_event.modifiers == KeyModifiers::CONTROL)
        {
            self.events.send(AppEvent::Quit);
            return Ok(());
        }

        match self.game_state {
            GameState::Title => {
                if let KeyCode::Enter = key_event.code {
                    self.start_game();
                }
            }
            GameState::Playing => {
                match key_event.code {
                    KeyCode::Char(c) => {
                        self.handle_typing(c);
                    }
                    KeyCode::Backspace => {
                        self.input.pop();
                    }
                    _ => {}
                }
            }
            GameState::Result => {
                if let KeyCode::Enter = key_event.code {
                    self.reset_game();
                }
            }
        }
        Ok(())
    }

    /// ゲーム開始
    fn start_game(&mut self) {
        use rand::seq::SliceRandom;

        self.game_state = GameState::Playing;
        self.current_question = 0;
        self.input.clear();
        self.correct_count = 0;
        self.miss_count = 0;
        self.start_time = Some(Instant::now());
        self.elapsed = Duration::ZERO;

        // 問題をシャッフル
        let mut rng = rand::rng();
        self.question_order = (0..QUESTIONS.len()).collect();
        self.question_order.shuffle(&mut rng);
    }

    /// タイピング処理
    fn handle_typing(&mut self, c: char) {
        let question_idx = self.question_order[self.current_question];
        let romaji = QUESTIONS[question_idx].romaji;

        // 次に入力すべき文字
        let expected_char = romaji.chars().nth(self.input.len());

        if let Some(expected) = expected_char {
            if c == expected {
                self.input.push(c);

                // 全部入力できたか確認
                if self.input == romaji {
                    self.correct_count += 1;
                    self.next_question();
                }
            } else {
                self.miss_count += 1;
            }
        }
    }

    /// 次の問題へ
    fn next_question(&mut self) {
        self.input.clear();
        self.current_question += 1;

        if self.current_question >= self.total_questions {
            self.game_state = GameState::Result;
            if let Some(start) = self.start_time {
                self.elapsed = start.elapsed();
            }
        }
    }

    /// ゲームをリセット
    fn reset_game(&mut self) {
        self.game_state = GameState::Title;
        self.current_question = 0;
        self.input.clear();
        self.correct_count = 0;
        self.miss_count = 0;
        self.start_time = None;
        self.elapsed = Duration::ZERO;
    }

    /// 現在の問題を取得
    pub fn current_question_data(&self) -> &Question {
        let idx = self.question_order[self.current_question];
        &QUESTIONS[idx]
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&mut self) {
        // プレイ中は経過時間を更新
        if self.game_state == GameState::Playing {
            if let Some(start) = self.start_time {
                self.elapsed = start.elapsed();
            }
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}
