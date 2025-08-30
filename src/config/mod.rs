/*!
 * Модуль конфігурації
 * 
 * Централізоване управління налаштуваннями програми.
 * Використовуємо serde для серіалізації/десеріалізації конфігу.
 */

use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::errors::{PlayerError, Result};

/// Підтримувані аудіоформати
const DEFAULT_AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "ogg", "m4a", "aac", "wma", "opus"
];

/// Основна конфігурація плеєра
/// 
/// Struct містить всі налаштування, які користувач може змінювати.
/// Derive макроси автоматично генерують потрібні реалізації:
/// - Debug: для виводу в консоль під час розробки
/// - Clone: для копіювання конфігурації
/// - Serialize/Deserialize: для збереження в файл
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerConfig {
    /// Директорія за замовчуванням для пошуку музики
    pub default_directory: PathBuf,
    
    /// Підтримувані розширення файлів
    pub supported_formats: Vec<String>,
    
    /// Тема інтерфейсу
    pub theme: ThemeConfig,
    
    /// Налаштування клавіатури
    pub keybindings: KeyBindings,
}

/// Конфігурація теми
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Колір активного елемента
    pub active_color: String,
    /// Колір неактивного елемента  
    pub inactive_color: String,
    /// Колір тексту
    pub text_color: String,
    /// Колір фону
    pub background_color: String,
}

/// Налаштування клавіш
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindings {
    pub quit: char,
    pub move_up: char,
    pub move_down: char,
    pub move_left: char,
    pub move_right: char,
    pub enter: char,
    pub search: char,
    pub play_pause: char,
    pub next_track: char,
    pub previous_track: char,
}

impl Default for PlayerConfig {
    /// Реалізація за замовчуванням
    /// 
    /// В Rust прийнято надавати розумні значення за замовчуванням.
    /// Це дозволяє програмі працювати навіть без файлу конфігурації.
    fn default() -> Self {
        Self {
            // Використовуємо home директорію користувача або поточну папку як fallback
            default_directory: dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from(".")),
            
            supported_formats: DEFAULT_AUDIO_EXTENSIONS
                .iter()
                .map(|s| s.to_string())
                .collect(),
                
            theme: ThemeConfig::default(),
            keybindings: KeyBindings::default(),
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            active_color: "Green".to_string(),
            inactive_color: "Cyan".to_string(), 
            text_color: "White".to_string(),
            background_color: "Black".to_string(),
        }
    }
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            quit: 'q',
            move_up: 'k',
            move_down: 'j',
            move_left: 'h', 
            move_right: 'l',
            enter: '\n',
            search: '/',
            play_pause: ' ',
            next_track: 'n',
            previous_track: 'p',
        }
    }
}

impl PlayerConfig {
    /// Завантажує конфігурацію з файлу або створює за замовчуванням
    /// 
    /// Pattern: спочатку пробуємо завантажити, якщо не вдається - використовуємо default
    pub fn load() -> Result<Self> {
        let config_path = Self::config_file_path()?;
        
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: PlayerConfig = toml::from_str(&content)
                .map_err(|e| PlayerError::ConfigError {
                    message: format!("Failed to parse config: {}", e)
                })?;
            Ok(config)
        } else {
            // Створюємо конфігурацію за замовчуванням і зберігаємо її
            let default_config = Self::default();
            default_config.save()?;
            Ok(default_config)
        }
    }
    
    /// Зберігає конфігурацію у файл
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_file_path()?;
        
        // Створюємо директорію якщо вона не існує
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)
            .map_err(|e| PlayerError::ConfigError {
                message: format!("Failed to serialize config: {}", e)
            })?;
            
        std::fs::write(&config_path, content)?;
        Ok(())
    }
    
    /// Повертає шлях до файлу конфігурації
    /// 
    /// Використовуємо стандартну директорію конфігурацій операційної системи
    fn config_file_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| PlayerError::ConfigError {
                message: "Could not determine config directory".to_string()
            })?;
            
        Ok(config_dir.join("terminal-player-rust").join("config.toml"))
    }
    
    /// Перевіряє чи підтримується формат файлу
    pub fn is_supported_format(&self, extension: &str) -> bool {
        self.supported_formats.contains(&extension.to_lowercase())
    }
}