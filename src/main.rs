/*!
 * Terminal Music Player - головний файл
 * 
 * Демонструє принципи чистої архітектури в Rust:
 * 1. Модульність - кожен модуль має свою відповідальність
 * 2. Обробка помилок - використання Result замість panic
 * 3. Конфігурація - централізоване управління налаштуваннями
 * 4. Розділення логіки - UI окремо від бізнес-логіки
 */

// Оголошення модулів - порядок важливий для залежностей
mod errors;        // Спочатку помилки - їх використовують всі інші модулі
mod config;        // Потім конфігурація
mod browser;       // Бізнес-логіка роботи з файлами
mod player;        // Бізнес-логіка плеєра
mod ui;            // UI компоненти
mod app;           // Головна логіка додатка

// Використовуємо наші модулі
use crate::{
    app::App,
    config::PlayerConfig,
    errors::Result,
};

/// Головна функція - точка входу в програму
/// 
/// В Rust async main потрібен для використання async/await
#[tokio::main]
async fn main() -> Result<()> {
    // Ініціалізуємо систему обробки помилок
    color_eyre::install()
        .map_err(|e| crate::errors::PlayerError::ConfigError {
            message: format!("Failed to initialize error reporting: {}", e)
        })?;

    // Завантажуємо конфігурацію
    let config = PlayerConfig::load()?;
    
    // Ініціалізуємо термінал
    let terminal = ratatui::init();
    
    // Створюємо і запускаємо додаток
    // У випадку помилки термінал все одно буде відновлено завдяки closure
    let app_result = {
        let mut app = App::new(config).await?;
        app.run(terminal).await
    };
    
    // Відновлюємо термінал в будь-якому випадку
    ratatui::restore();
    
    // Повертаємо результат
    app_result
}
