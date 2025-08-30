# 🎵 Terminal Music Player

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Build Status](https://img.shields.io/github/workflow/status/Knotty123230/terminal-player-rust/CI)](https://github.com/Knotty123230/terminal-player-rust/actions)

> A beautiful, fast, and feature-rich terminal music player built with Rust 🦀

![Demo](https://user-images.githubusercontent.com/demo.gif)

## ✨ Features

🎵 **Full Audio Support** - MP3, FLAC, WAV, OGG, M4A, AAC, WMA, OPUS  
🔍 **Real-time Search** - Instant directory filtering as you type  
⌨️ **Vim-style Navigation** - Intuitive keyboard controls  
🎛️ **Rich Player Interface** - Auto-switching to player view with full metadata  
🔊 **Volume Control** - Seamless audio level management  
🎨 **Modern TUI** - Beautiful terminal interface with ratatui  
⚙️ **TOML Configuration** - Customizable settings and themes  
🚀 **Clean Architecture** - Modular Rust design with proper error handling  

## 🚀 Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/Knotty123230/terminal-player-rust.git
cd terminal-player-rust

# Build and run
cargo build --release
cargo run
```

### Usage

```bash
# Start the player
./target/release/terminal-player-rust

# Or run directly with cargo
cargo run
```

## ⌨️ Controls

### File Browser
| Key | Action |
|-----|--------|
| `↑/k` | Move up |
| `↓/j` | Move down |
| `Tab` | Switch between directories/files |
| `Enter` | Open directory / Play file |
| `Backspace` | Go up one directory |
| `/` | Search directories |
| `c` | Clear search filter |
| `q` | Quit |

### Player View
| Key | Action |
|-----|--------|
| `Space` | Play/Pause |
| `n` | Next track |
| `p` | Previous track |
| `+/=` | Volume up |
| `-` | Volume down |
| `b` | Back to browser |
| `q` | Quit |

### Search Mode
| Key | Action |
|-----|--------|
| `Type` | Filter directories |
| `Enter` | Exit search (keep filter) |
| `Esc` | Exit search (clear filter) |

## 🏗️ Architecture

This project showcases clean Rust architecture principles:

```
src/
├── errors/         # Centralized error handling
├── config/         # Configuration management  
├── browser/        # File system business logic
├── player/         # Audio player business logic
├── ui/             # UI components (separated from logic)
└── app/            # Application orchestration
```

### Key Design Principles

- **Modular Structure** - Each module has a single responsibility
- **Error Handling** - Uses `Result<T>` instead of panicking
- **Configuration** - Centralized settings management
- **Composition over Inheritance** - Clean interfaces between modules
- **Testability** - Easy to test individual components

## ⚙️ Configuration

Configuration is stored in `~/.config/terminal-player-rust/config.toml`:

```toml
default_directory = "/Users/username/Music"
supported_formats = ["mp3", "flac", "wav", "ogg", "m4a", "aac", "wma", "opus"]

[theme]
active_color = "Green"
inactive_color = "Cyan"
text_color = "White"
background_color = "Black"

[keybindings]
quit = 'q'
move_up = 'k'
move_down = 'j'
# ... more keybindings
```

## 🛠️ Development

### Prerequisites

- Rust 1.70 or higher
- A terminal that supports 256 colors

### Building from Source

```bash
# Clone the repository
git clone https://github.com/Knotty123230/terminal-player-rust.git
cd terminal-player-rust

# Install dependencies and build
cargo build

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run

# Build optimized release
cargo build --release
```

### Code Quality

```bash
# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings

# Security audit
cargo audit

# Generate documentation
cargo doc --open
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_audio_file_creation

# Run benchmarks
cargo bench
```

## 📦 Dependencies

- **[ratatui](https://github.com/ratatui-org/ratatui)** - Terminal UI framework
- **[rodio](https://github.com/RustAudio/rodio)** - Audio playback
- **[crossterm](https://github.com/crossterm-rs/crossterm)** - Cross-platform terminal manipulation
- **[serde](https://serde.rs/)** - Configuration serialization
- **[tokio](https://tokio.rs/)** - Async runtime
- **[thiserror](https://github.com/dtolnay/thiserror)** - Error handling
- **[audiotags](https://github.com/tikhonp/audiotags-rs)** - Audio metadata reading

## 🚧 Roadmap

- [ ] Playlist support
- [ ] Equalizer
- [ ] Visualization
- [ ] Multiple theme support
- [ ] Plugin system
- [ ] Remote control API
- [ ] Lyrics display
- [ ] Music library database

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

### Development Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests if applicable
5. Ensure all tests pass (`cargo test`)
6. Run clippy (`cargo clippy`)
7. Format code (`cargo fmt`)
8. Commit your changes (`git commit -am 'Add amazing feature'`)
9. Push to the branch (`git push origin feature/amazing-feature`)
10. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [Rust Audio community](https://github.com/RustAudio) for excellent audio libraries
- [ratatui team](https://github.com/ratatui-org/ratatui) for the amazing TUI framework
- All the contributors who make this project better

## 📞 Support

If you encounter any issues or have questions:

- [Open an issue](https://github.com/Knotty123230/terminal-player-rust/issues)
- [Discussions](https://github.com/Knotty123230/terminal-player-rust/discussions)



