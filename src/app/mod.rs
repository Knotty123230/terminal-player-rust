
use std::time::Duration;
use crossterm::event::{self, KeyCode};
use ratatui::{
    DefaultTerminal, Frame, 
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, TableState, Wrap},
};

use crate::{
    browser::AudioFileBrowser,
    config::PlayerConfig,
    player::AudioPlayer,
    errors::Result,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Running,
    Quitting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Browser,
    Player,
}
pub struct App {
    _config: PlayerConfig,
    file_browser: AudioFileBrowser,
    audio_player: AudioPlayer,
    mode: AppMode,
    view_mode: ViewMode,
    dir_state: TableState,
    file_state: TableState,
    dir_focus: bool,
    search_mode: bool,
    search_query: String,
}

impl App {
    pub async fn new(config: PlayerConfig) -> Result<Self> {
        let mut file_browser = AudioFileBrowser::new(
            config.default_directory.clone(),
            config.clone(),
        )?;
        
        file_browser.load_directory().await?;
        let audio_player = AudioPlayer::new()?;
        
        Ok(Self {
            _config: config,
            file_browser,
            audio_player,
            mode: AppMode::Running,
            view_mode: ViewMode::Browser, 
            dir_state: TableState::default().with_selected(Some(0)),
            file_state: TableState::default().with_selected(Some(0)),
            dir_focus: true,
            search_mode: false,
            search_query: String::new(),
        })
    }
    
    pub async fn run(&mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while self.is_running() {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events().await?;
        }
        Ok(())
    }
    
    fn is_running(&self) -> bool {
        self.mode == AppMode::Running
    }
    
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        
        let layout = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ]).split(area);
        let title = Paragraph::new("🎵 Terminal Music Player (Refactored)")
            .block(Block::default().borders(Borders::ALL).title("Player"))
            .style(Style::default().fg(Color::Cyan));
        frame.render_widget(title, layout[0]);
        
        // Статус бар
        let status_message = if self.search_mode {
            format!(
                "🔍 SEARCH MODE | Query: '{}' | Enter/Esc-exit | Dirs: {}", 
                self.search_query,
                self.file_browser.total_directories()
            )
        } else if !self.search_query.is_empty() {
            format!(
                "Dir: {} | Files: {} | Dirs: {} (filtered by '{}') | Controls: c-clear filter, q-quit, Tab-switch, Enter-play, Backspace-up, /-search", 
                self.file_browser.current_path().file_name()
                    .and_then(|n| n.to_str()).unwrap_or("Unknown"),
                self.file_browser.total_files(),
                self.file_browser.total_directories(),
                self.search_query
            )
        } else {
            format!(
                "Dir: {} | Files: {} | Dirs: {} | Controls: q-quit, Tab-switch, Enter-play, Backspace-up, /-search", 
                self.file_browser.current_path().file_name()
                    .and_then(|n| n.to_str()).unwrap_or("Unknown"),
                self.file_browser.total_files(),
                self.file_browser.total_directories()
            )
        };
        let status = Paragraph::new(status_message)
            .block(Block::default().borders(Borders::ALL).title("Status"))
            .style(Style::default().fg(Color::Green));
        frame.render_widget(status, layout[2]);
        
        // Основна область - розділяємо на дві частини
        let main_layout = Layout::horizontal([
            Constraint::Percentage(50), // Ліва частина (директорії + пошук)
            Constraint::Percentage(50), // Права частина (файли)
        ]).split(layout[1]);
        
        match self.view_mode {
            ViewMode::Browser => {
                // Ліва частина: пошук + директорії
                let left_layout = Layout::vertical([
                    Constraint::Length(3), // Пошукове поле
                    Constraint::Min(0),    // Директорії
                ]).split(main_layout[0]);
                
                // Пошукове поле
                self.render_search(frame, left_layout[0]);
                
                // Таблиця директорій
                self.render_directories(frame, left_layout[1]);
                
                // Таблиця файлів
                self.render_files(frame, main_layout[1]);
            }
            ViewMode::Player => {
                // Показуємо плеєр на весь основний екран
                self.render_player_full(frame, layout[1]);
            }
        }
    }
    
    fn render_directories(&mut self, frame: &mut Frame, area: Rect) {
        use ratatui::widgets::{Block, Borders, Cell, Row, Table};
        
        let header = Row::new(vec!["Directory"]).height(1);
        let rows: Vec<Row> = self.file_browser.directories()
            .iter()
            .map(|dir| {
                let name = dir.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Invalid UTF-8");
                Row::new(vec![Cell::from(format!("📁 {}", name))])
            })
            .collect();
        
        let border_color = if self.dir_focus { Color::Green } else { Color::Cyan };
        
        let table = Table::new(rows, [Constraint::Percentage(100)])
            .header(header)
            .block(Block::default()
                .borders(Borders::ALL)
                .title(format!("📁 Directories ({})", self.file_browser.total_directories()))
                .border_style(Style::default().fg(border_color)))
            .highlight_symbol("▶ ")
            .row_highlight_style(Style::default().bg(Color::DarkGray).fg(Color::Yellow));
        
        frame.render_stateful_widget(table, area, &mut self.dir_state);
    }
    
    fn render_files(&mut self, frame: &mut Frame, area: Rect) {
        use ratatui::widgets::{Block, Borders, Cell, Row, Table};
        
        let header = Row::new(vec!["Audio File", "Extension"]).height(1);
        let rows: Vec<Row> = self.file_browser.files()
            .iter()
            .map(|file| {
                Row::new(vec![
                    Cell::from(format!("🎵 {}", file.name)),
                    Cell::from(file.extension.clone())
                ])
            })
            .collect();
        
        let border_color = if !self.dir_focus { Color::Green } else { Color::Cyan };
        
        let table = Table::new(rows, [Constraint::Percentage(70), Constraint::Percentage(30)])
            .header(header)
            .block(Block::default()
                .borders(Borders::ALL)
                .title(format!("🎵 Audio Files ({})", self.file_browser.total_files()))
                .border_style(Style::default().fg(border_color)))
            .highlight_symbol("▶ ")
            .row_highlight_style(Style::default().bg(Color::DarkGray).fg(Color::Yellow));
        
        frame.render_stateful_widget(table, area, &mut self.file_state);
    }
    
    fn render_search(&self, frame: &mut Frame, area: Rect) {
        let border_color = if self.search_mode { Color::Green } else { Color::Cyan };
        
        let search_text = if self.search_mode {
            format!("🔍 Search: {}", self.search_query)
        } else if !self.search_query.is_empty() {
            format!("🔍 Filter: '{}' (press 'c' to clear)", self.search_query)
        } else {
            "🔍 Press '/' to search".to_string()
        };
        
        let search_widget = Paragraph::new(search_text)
            .block(Block::default()
                .borders(Borders::ALL)
                .title("Directory Search")
                .border_style(Style::default().fg(border_color)))
            .style(Style::default().fg(Color::Yellow));
        
        frame.render_widget(search_widget, area);
    }
    
    fn render_player_full(&self, frame: &mut Frame, area: Rect) {
        let track = self.audio_player.current_track();
        let state = self.audio_player.state();
        let volume = self.audio_player.volume();
        
        let content = if let Some(metadata) = track {
            let state_text = match state {
                crate::player::PlayerState::Playing => "▶ Playing",
                crate::player::PlayerState::Paused => "⏸ Paused", 
                crate::player::PlayerState::Stopped => "⏹ Stopped",
                crate::player::PlayerState::Loaded => "⏯ Loaded",
            };
            
            format!(
                "🎵 Now Playing\n\n\
                ♪ Title: {}\n\
                👤 Artist: {}\n\
                💿 Album: {}\n\
                📁 File: {}\n\n\
                ⏯ Status: {}\n\
                🔊 Volume: {:.0}%\n\n\
                ⌨️ Controls:\n\
                Space - Play/Pause\n\
                n - Next track\n\
                p - Previous track\n\
                +/- - Volume up/down\n\
                b - Back to browser\n\
                q - Quit",
                metadata.title,
                metadata.artist,
                metadata.album,
                metadata.file_path.split('/').last().unwrap_or("Unknown"),
                state_text,
                volume * 100.0
            )
        } else {
            "🎵 Music Player\n\n\
            No track loaded\n\n\
            Press 'b' to go back to browser\n\
            Press 'q' to quit".to_string()
        };
        
        let player_widget = Paragraph::new(content)
            .block(Block::default()
                .borders(Borders::ALL)
                .title("🎵 Music Player")
                .border_style(Style::default().fg(Color::Green)))
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: true });
        
        frame.render_widget(player_widget, area);
    }
    
    async fn handle_events(&mut self) -> Result<()> {
        let timeout = Duration::from_millis(50);
        
        if !event::poll(timeout)? {
            return Ok(());
        }
        
        if let Ok(event) = event::read() {
            if let crossterm::event::Event::Key(key) = event {
                if self.search_mode {
                    // В режимі пошуку
                    match key.code {
                        KeyCode::Char(c) => {
                            self.search_query.push(c);
                            self.apply_search();
                        }
                        KeyCode::Backspace => {
                            self.search_query.pop();
                            self.apply_search();
                        }
                        KeyCode::Enter => {
                            // Вийти з пошуку, але залишити фільтр
                            self.search_mode = false;
                        }
                        KeyCode::Esc => {
                            // Вийти з пошуку та очистити фільтр
                            self.exit_search().await?;
                        }
                        _ => {}
                    }
                } else {
                    // Звичайний режим - розрізняємо браузер та плеєр
                    match self.view_mode {
                        ViewMode::Browser => {
                            match key.code {
                                KeyCode::Char('q') => {
                                    self.mode = AppMode::Quitting;
                                }
                                KeyCode::Up | KeyCode::Char('k') => {
                                    self.move_up();
                                }
                                KeyCode::Down | KeyCode::Char('j') => {
                                    self.move_down();
                                }
                                KeyCode::Tab => {
                                    self.switch_focus();
                                }
                                KeyCode::Enter => {
                                    self.handle_enter().await?;
                                }
                                KeyCode::Backspace => {
                                    self.go_back().await?;
                                }
                                KeyCode::Char('/') => {
                                    self.toggle_search();
                                }
                                KeyCode::Char('c') => {
                                    self.clear_filter().await?;
                                }
                                KeyCode::Char('p') => {
                                    // Переключитися на плеєр вручну
                                    self.view_mode = ViewMode::Player;
                                }
                                _ => {}
                            }
                        }
                        ViewMode::Player => {
                            match key.code {
                                KeyCode::Char('q') => {
                                    self.mode = AppMode::Quitting;
                                }
                                KeyCode::Char('b') => {
                                    // Повернутися до браузера
                                    self.view_mode = ViewMode::Browser;
                                }
                                KeyCode::Char(' ') => {
                                    self.audio_player.toggle_playback()?;
                                }
                                KeyCode::Char('n') => {
                                    self.next_track().await?;
                                }
                                KeyCode::Char('p') => {
                                    self.previous_track().await?;
                                }
                                KeyCode::Char('+') | KeyCode::Char('=') => {
                                    let current_volume = self.audio_player.volume();
                                    self.audio_player.set_volume(current_volume + 0.1)?;
                                }
                                KeyCode::Char('-') => {
                                    let current_volume = self.audio_player.volume();
                                    self.audio_player.set_volume(current_volume - 0.1)?;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    // === Методи навігації ===
    
    fn move_up(&mut self) {
        if self.dir_focus {
            self.dir_state.select_previous();
        } else {
            self.file_state.select_previous();
        }
    }
    
    fn move_down(&mut self) {
        if self.dir_focus {
            self.dir_state.select_next();
        } else {
            self.file_state.select_next();
        }
    }
    
    fn switch_focus(&mut self) {
        self.dir_focus = !self.dir_focus;
    }
    
    async fn handle_enter(&mut self) -> Result<()> {
        if self.dir_focus {
            // Перейти в директорію
            if let Some(selected) = self.dir_state.selected() {
                let dir_path = {
                    let dirs = self.file_browser.directories();
                    dirs.get(selected).cloned()
                };
                
                if let Some(dir_path) = dir_path {
                    self.file_browser.navigate_to(&dir_path).await?;
                    self.dir_state.select(Some(0));
                    self.file_state.select(Some(0));
                }
            }
        } else {
            // Відтворити файл
            if let Some(selected) = self.file_state.selected() {
                let file_path = {
                    let files = self.file_browser.files();
                    files.get(selected).map(|f| f.path.clone())
                };
                
                if let Some(file_path) = file_path {
                    self.audio_player.play_file(&file_path)?;
                    // Автоматично переключаємося на плеєр при старті музики
                    self.view_mode = ViewMode::Player;
                }
            }
        }
        Ok(())
    }
    
    // === Методи навігації ===
    
    async fn go_back(&mut self) -> Result<()> {
        self.file_browser.go_up().await?;
        self.dir_state.select(Some(0));
        self.file_state.select(Some(0));
        Ok(())
    }
    
    // === Методи пошуку ===
    
    fn toggle_search(&mut self) {
        if !self.search_mode {
            self.search_mode = true;
            self.search_query.clear();
            self.dir_focus = true; // Пошук тільки по директоріях
        }
    }
    
    fn apply_search(&mut self) {
        self.file_browser.filter_directories(&self.search_query);
        self.dir_state.select(Some(0));
    }
    
    async fn exit_search(&mut self) -> Result<()> {
        self.search_mode = false;
        self.search_query.clear();
        self.file_browser.clear_filter();
        self.dir_state.select(Some(0));
        Ok(())
    }
    
    async fn clear_filter(&mut self) -> Result<()> {
        self.search_query.clear();
        self.file_browser.clear_filter();
        self.dir_state.select(Some(0));
        Ok(())
    }
    
    // === Методи управління плеєром ===
    
    async fn next_track(&mut self) -> Result<()> {
        // Переходимо до наступного файлу в списку
        if let Some(current_selected) = self.file_state.selected() {
            let total_files = self.file_browser.files().len();
            if total_files > 0 {
                let next_index = if current_selected + 1 >= total_files {
                    0 // Зациклюємо на початок
                } else {
                    current_selected + 1
                };
                
                self.file_state.select(Some(next_index));
                
                // Відтворюємо наступний файл
                let file_path = {
                    let files = self.file_browser.files();
                    files.get(next_index).map(|f| f.path.clone())
                };
                
                if let Some(file_path) = file_path {
                    self.audio_player.play_file(&file_path)?;
                }
            }
        }
        Ok(())
    }
    
    async fn previous_track(&mut self) -> Result<()> {
        // Переходимо до попереднього файлу в списку
        if let Some(current_selected) = self.file_state.selected() {
            let total_files = self.file_browser.files().len();
            if total_files > 0 {
                let prev_index = if current_selected == 0 {
                    total_files - 1 // Зациклюємо на кінець
                } else {
                    current_selected - 1
                };
                
                self.file_state.select(Some(prev_index));
                
                // Відтворюємо попередній файл
                let file_path = {
                    let files = self.file_browser.files();
                    files.get(prev_index).map(|f| f.path.clone())
                };
                
                if let Some(file_path) = file_path {
                    self.audio_player.play_file(&file_path)?;
                }
            }
        }
        Ok(())
    }
}


