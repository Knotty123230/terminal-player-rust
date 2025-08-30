/*!
 * C4V> ?;5T@ - >A=>2=0 ;>3V:0 2V4B2>@5==O
 *
 * &59 <>4C;L 2V4?>2V40T BV;L:8 70 @>1>BC 7 0C4V>,
 * =5 7=0T =VG>3> ?@> UI 01> D09;>2C A8AB5<C
 */

use std::{
    fs::File,
    io::BufReader,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use audiotags::Tag;
use rodio::{Decoder, OutputStream, Sink};

use crate::errors::{PlayerError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<Duration>,
    pub file_path: String,
}

impl Default for TrackMetadata {
    fn default() -> Self {
        Self {
            title: "Unknown Track".to_string(),
            artist: "Unknown Artist".to_string(),
            album: "Unknown Album".to_string(),
            duration: None,
            file_path: String::new(),
        }
    }
}

/// !B0= ?;5T@0
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Stopped,
    Loaded,
    Playing,
    Paused,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState::Stopped
    }
}

/// A=>2=89 0C4V> ?;5T@
pub struct AudioPlayer {
    _stream: OutputStream,
    stream_handle: rodio::OutputStreamHandle,
    sink: Option<Sink>,
    state: Arc<Mutex<PlayerState>>,
    current_track: Arc<Mutex<Option<TrackMetadata>>>,
    volume: Arc<Mutex<f32>>,
}

impl AudioPlayer {
    pub fn new() -> Result<Self> {
        let (_stream, stream_handle) =
            OutputStream::try_default().map_err(|e| PlayerError::AudioError {
                message: format!("Failed to initialize audio output: {}", e),
            })?;

        Ok(Self {
            _stream,
            stream_handle,
            sink: None,
            state: Arc::new(Mutex::new(PlayerState::Stopped)),
            current_track: Arc::new(Mutex::new(None)),
            volume: Arc::new(Mutex::new(0.7)),
        })
    }

    pub fn play_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();

        if !path.exists() {
            return Err(PlayerError::FileNotFound {
                path: path.to_path_buf(),
            });
        }

        let metadata = self.read_metadata(path)?;
        self.stop();

        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let source = Decoder::new(reader).map_err(|e| PlayerError::AudioError {
            message: format!("Failed to decode audio file: {}", e),
        })?;

        let sink = Sink::try_new(&self.stream_handle)?;
        let volume = *self.volume.lock().unwrap();
        sink.set_volume(volume);
        sink.append(source);

        self.sink = Some(sink);
        *self.state.lock().unwrap() = PlayerState::Playing;
        *self.current_track.lock().unwrap() = Some(metadata);

        Ok(())
    }

    pub fn pause(&self) -> Result<()> {
        if let Some(ref sink) = self.sink {
            sink.pause();
            *self.state.lock().unwrap() = PlayerState::Paused;
            Ok(())
        } else {
            Err(PlayerError::NoFileLoaded)
        }
    }

    pub fn resume(&self) -> Result<()> {
        if let Some(ref sink) = self.sink {
            sink.play();
            *self.state.lock().unwrap() = PlayerState::Playing;
            Ok(())
        } else {
            Err(PlayerError::NoFileLoaded)
        }
    }

    pub fn toggle_playback(&self) -> Result<()> {
        let state = *self.state.lock().unwrap();
        match state {
            PlayerState::Playing => self.pause(),
            PlayerState::Paused => self.resume(),
            _ => Err(PlayerError::NoFileLoaded),
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        *self.state.lock().unwrap() = PlayerState::Stopped;
        *self.current_track.lock().unwrap() = None;
    }

    pub fn set_volume(&self, volume: f32) -> Result<()> {
        let volume = volume.clamp(0.0, 1.0);

        if let Some(ref sink) = self.sink {
            sink.set_volume(volume);
        }

        *self.volume.lock().unwrap() = volume;
        Ok(())
    }

    pub fn volume(&self) -> f32 {
        *self.volume.lock().unwrap()
    }

    pub fn state(&self) -> PlayerState {
        *self.state.lock().unwrap()
    }

    pub fn current_track(&self) -> Option<TrackMetadata> {
        self.current_track.lock().unwrap().clone()
    }

    pub fn is_finished(&self) -> bool {
        self.sink.as_ref().map_or(true, |sink| sink.empty())
    }

    fn read_metadata<P: AsRef<Path>>(&self, path: P) -> Result<TrackMetadata> {
        let path = path.as_ref();

        let metadata = match Tag::new().read_from_path(path) {
            Ok(tag) => TrackMetadata {
                title: tag.title().unwrap_or("Unknown Track").to_string(),
                artist: tag.artist().unwrap_or("Unknown Artist").to_string(),
                album: tag
                    .album()
                    .map_or("Unknown Album".to_string(), |a| a.title.to_string()),
                duration: tag.duration().map(|d| Duration::from_secs(d as u64)),
                file_path: path.to_string_lossy().to_string(),
            },
            Err(_) => {
                let file_name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                TrackMetadata {
                    title: file_name,
                    file_path: path.to_string_lossy().to_string(),
                    ..Default::default()
                }
            }
        };

        Ok(metadata)
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

