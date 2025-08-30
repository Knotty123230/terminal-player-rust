/*!
 * UI компоненти
 * 
 * Простий приклад розділення UI компонентів
 */

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{
        Block, Borders, Paragraph, StatefulWidget,
        Table, TableState, Widget,
    },
};

use crate::{
    browser::AudioFile,
    player::{PlayerState, TrackMetadata},
    config::PlayerConfig,
};
use std::path::PathBuf;

/// Таблиця файлів - відображає аудіофайли
pub struct FileTable<'a> {
    files: &'a [AudioFile],
    is_active: bool,
    config: &'a PlayerConfig,
}

impl<'a> FileTable<'a> {
    pub fn new(files: &'a [AudioFile], is_active: bool, config: &'a PlayerConfig) -> Self {
        Self {
            files,
            is_active,
            config,
        }
    }
}

impl<'a> StatefulWidget for FileTable<'a> {
    type State = TableState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let border_style = if self.is_active {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::Cyan)
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title("Files")
            .border_style(border_style);

        // Заглушка - просто порожня таблиця
        let table = Table::default()
            .block(block)
            .highlight_symbol(">> ");

        StatefulWidget::render(table, area, buf, state);
    }
}

/// Таблиця директорій
pub struct DirectoryTable<'a> {
    directories: &'a [PathBuf],
    is_active: bool,
}

impl<'a> DirectoryTable<'a> {
    pub fn new(directories: &'a [PathBuf], is_active: bool) -> Self {
        Self {
            directories,
            is_active,
        }
    }
}

impl<'a> StatefulWidget for DirectoryTable<'a> {
    type State = TableState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title("Directories");

        let table = Table::default().block(block);
        StatefulWidget::render(table, area, buf, state);
    }
}

/// Віджет плеєра
pub struct PlayerWidget<'a> {
    track_metadata: Option<&'a TrackMetadata>,
    player_state: PlayerState,
    volume: f32,
    is_active: bool,
}

impl<'a> PlayerWidget<'a> {
    pub fn new(
        track_metadata: Option<&'a TrackMetadata>,
        player_state: PlayerState,
        volume: f32,
        is_active: bool,
    ) -> Self {
        Self {
            track_metadata,
            player_state,
            volume,
            is_active,
        }
    }
}

impl<'a> Widget for PlayerWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let widget = Paragraph::new("Player Widget")
            .block(Block::default().borders(Borders::ALL).title("Player"));
        widget.render(area, buf);
    }
}

/// Поле пошуку
pub struct SearchInput<'a> {
    input: &'a str,
    is_active: bool,
}

impl<'a> SearchInput<'a> {
    pub fn new(input: &'a str, is_active: bool) -> Self {
        Self { input, is_active }
    }
}

impl<'a> Widget for SearchInput<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let widget = Paragraph::new(self.input)
            .block(Block::default().borders(Borders::ALL).title("Search"));
        widget.render(area, buf);
    }
}

/// Статус бар
pub struct StatusBar<'a> {
    message: &'a str,
}

impl<'a> StatusBar<'a> {
    pub fn new(message: &'a str) -> Self {
        Self { message }
    }
}

impl<'a> Widget for StatusBar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let widget = Paragraph::new(self.message)
            .block(Block::default().borders(Borders::ALL).title("Status"));
        widget.render(area, buf);
    }
}