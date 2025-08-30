/*!
 * Модуль браузера аудіофайлів
 *
 * Відповідальний за:
 * - Навігацію по файловій системі
 * - Пошук аудіофайлів
 * - Фільтрацію та сортування
 * - Отримання метаданих
 */

use std::{
    fs::read_dir,
    path::{Path, PathBuf},
};

use crate::config::PlayerConfig;
use crate::errors::{PlayerError, Result};

fn format_file_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = size as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{:.0} {}", size, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}

/// Представляє аудіофайл з метаданими
///
/// Struct vs Class в інших мовах:
/// - Всі поля публічні за замовчуванням (можна змінити з pub)
/// - Немає наслідування, натомість використовуємо композицію
/// - Методи додаємо через impl блоки
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioFile {
    /// Повний шлях до файлу
    pub path: PathBuf,
    /// Ім'я файлу без розширення
    pub name: String,
    /// Розширення файлу
    pub extension: String,
    /// Розмір файлу в байтах (опціонально)
    pub size: Option<u64>,
}

impl AudioFile {
    /// Створює новий AudioFile з автоматичним парсингом шляху
    ///
    /// В Rust прийнято мати декілька конструкторів через associated functions
    pub fn new(path: PathBuf) -> Result<Self> {
        // Перевіряємо що файл існує
        if !path.exists() {
            return Err(PlayerError::FileNotFound { path });
        }

        // Отримуємо ім'я файлу без розширення
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or(PlayerError::InvalidPath)?
            .to_string();

        // Отримуємо розширення
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .ok_or(PlayerError::InvalidPath)?
            .to_lowercase();

        // Пробуємо отримати розмір файлу
        let size = std::fs::metadata(&path).map(|meta| meta.len()).ok();

        Ok(Self {
            path,
            name,
            extension,
            size,
        })
    }

    /// Повертає шлях як рядок з обробкою помилок
    ///
    /// Замість .unwrap() використовуємо безпечну конвертацію
    pub fn path_str(&self) -> Result<&str> {
        self.path.to_str().ok_or(PlayerError::InvalidPath)
    }

    /// Повертає дані для відображення в таблиці
    pub fn display_data(&self) -> Result<[String; 4]> {
        Ok([
            self.path_str()?.to_string(),
            self.name.clone(),
            self.extension.clone(),
            self.size
                .map_or("Unknown".to_string(), |s| format_file_size(s)),
        ])
    }

    /// Перевіряє чи є файл аудіо форматом
    pub fn is_audio_format(&self, config: &PlayerConfig) -> bool {
        config.is_supported_format(&self.extension)
    }
}

/// Браузер аудіофайлів - головний клас для навігації
///
/// Principle of Single Responsibility: цей клас відповідає тільки за
/// роботу з файловою системою та пошук аудіофайлів
#[derive(Debug)]
pub struct AudioFileBrowser {
    /// Поточна директорія
    current_path: PathBuf,
    /// Знайдені аудіофайли
    files: Vec<AudioFile>,
    /// Доступні директорії
    directories: Vec<PathBuf>,
    /// Оригінальний список директорій (для фільтрації)
    original_directories: Vec<PathBuf>,
    /// Конфігурація (для перевірки підтримуваних форматів)
    config: PlayerConfig,
}

impl AudioFileBrowser {
    /// Створює новий браузер
    pub fn new(path: PathBuf, config: PlayerConfig) -> Result<Self> {
        if !path.exists() {
            return Err(PlayerError::FileNotFound { path });
        }

        if !path.is_dir() {
            return Err(PlayerError::ConfigError {
                message: "Path must be a directory".to_string(),
            });
        }

        Ok(Self {
            current_path: path,
            files: Vec::new(),
            directories: Vec::new(),
            original_directories: Vec::new(),
            config,
        })
    }

    /// Завантажує вміст поточної директорії
    ///
    /// Async функція - дозволяє не блокувати UI під час сканування великих директорій
    pub async fn load_directory(&mut self) -> Result<()> {
        // Очищуємо попередні результати
        self.files.clear();
        self.directories.clear();

        // Читаємо директорію
        let entries = read_dir(&self.current_path)?;

        // Обробляємо кожен елемент
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                // Додаємо директорію
                self.directories.push(path);
            } else if file_type.is_file() {
                // Пробуємо створити AudioFile, ігноруємо помилки
                if let Ok(audio_file) = AudioFile::new(path) {
                    if audio_file.is_audio_format(&self.config) {
                        self.files.push(audio_file);
                    }
                }
            }
        }

        // Сортуємо для консистентності
        self.files.sort_by(|a, b| a.name.cmp(&b.name));
        self.directories.sort();

        // Зберігаємо оригінальний список для фільтрації
        self.original_directories = self.directories.clone();

        Ok(())
    }

    /// Навігація до вказаної директорії
    pub async fn navigate_to(&mut self, path: &Path) -> Result<()> {
        if !path.exists() {
            return Err(PlayerError::FileNotFound {
                path: path.to_path_buf(),
            });
        }

        if !path.is_dir() {
            return Err(PlayerError::ConfigError {
                message: "Path must be a directory".to_string(),
            });
        }

        self.current_path = path.to_path_buf();
        self.load_directory().await
    }

    /// Піднімається на рівень вгору
    pub async fn go_up(&mut self) -> Result<()> {
        let parent = self
            .current_path
            .parent()
            .ok_or_else(|| PlayerError::ConfigError {
                message: "Already at root directory".to_string(),
            })?
            .to_path_buf();

        self.navigate_to(&parent).await
    }

    /// Фільтрує директорії за пошуковим запитом
    pub fn filter_directories(&mut self, query: &str) {
        if query.is_empty() {
            self.clear_filter();
            return;
        }

        // Зберігаємо оригінал якщо це перший фільтр
        if self.original_directories.is_empty() {
            self.original_directories = self.directories.clone();
        }

        let query_lower = query.to_lowercase();
        self.directories = self
            .original_directories
            .iter()
            .filter(|dir| {
                dir.file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.to_lowercase().contains(&query_lower))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
    }

    /// Очищує фільтр
    pub fn clear_filter(&mut self) {
        if !self.original_directories.is_empty() {
            self.directories = self.original_directories.clone();
            self.original_directories.clear();
        }
    }

    pub fn current_path(&self) -> &Path {
        &self.current_path
    }

    pub fn files(&self) -> &[AudioFile] {
        &self.files
    }

    pub fn directories(&self) -> &[PathBuf] {
        &self.directories
    }

    pub fn total_files(&self) -> usize {
        self.files.len()
    }

    pub fn total_directories(&self) -> usize {
        self.directories.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_audio_file_creation() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.mp3");
        fs::write(&file_path, b"fake mp3 content").unwrap();

        let audio_file = AudioFile::new(file_path.clone()).unwrap();

        assert_eq!(audio_file.name, "test");
        assert_eq!(audio_file.extension, "mp3");
        assert_eq!(audio_file.path, file_path);
    }

}

