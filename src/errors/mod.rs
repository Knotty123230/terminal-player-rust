/*!
 * Модуль обробки помилок
 * 
 * В Rust прийнято створювати власні типи помилок для кращого контролю
 * і зрозумілості коду. Використовуємо thiserror для автоматичної генерації
 * реалізацій стандартних трейтів.
 */

use std::io;
use std::path::PathBuf;

/// Основний тип помилок для музичного плеєра
/// 
/// Enum дозволяє нам описати всі можливі типи помилок в одному місці
/// та обробляти їх централізовано
#[derive(thiserror::Error, Debug)]
pub enum PlayerError {
    /// Помилка при роботі з файловою системою
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    /// Файл не знайдено
    #[error("File not found: {path}")]
    FileNotFound { path: PathBuf },

    /// Непідтримуваний формат файлу
    #[error("Unsupported audio format: {extension}")]
    UnsupportedFormat { extension: String },

    /// Помилка при відтворенні аудіо
    #[error("Audio playback error: {message}")]
    AudioError { message: String },

    /// Помилка при читанні метаданих
    #[error("Failed to read metadata from: {path}")]
    MetadataError { path: PathBuf },

    /// Неправильний шлях (не UTF-8)
    #[error("Invalid path: contains non-UTF-8 characters")]
    InvalidPath,

    /// Файл не завантажений в плеєр
    #[error("No file currently loaded in player")]
    NoFileLoaded,

    /// Помилка конфігурації
    #[error("Configuration error: {message}")]
    ConfigError { message: String },
}

/// Спеціалізований Result тип для нашого проекту
/// 
/// Це дозволяє нам писати просто Result<T> замість Result<T, PlayerError>
/// в усіх функціях нашого проекту
pub type Result<T> = std::result::Result<T, PlayerError>;

/// Конвертер з rodio помилок
impl From<rodio::PlayError> for PlayerError {
    fn from(err: rodio::PlayError) -> Self {
        PlayerError::AudioError {
            message: err.to_string(),
        }
    }
}

/// Конвертер з audiotags помилок  
impl From<audiotags::Error> for PlayerError {
    fn from(_err: audiotags::Error) -> Self {
        PlayerError::MetadataError {
            path: PathBuf::from("unknown"),
        }
    }
}