use crate::config::{audio::AudioConfig, input::InputConfig, view::ViewConfig};

pub mod audio;
pub mod input;
pub mod view;

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct QBoyAppConfig {
    pub input: InputConfig,
    pub view: ViewConfig,
    pub audio: AudioConfig,
}
