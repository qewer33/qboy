use crate::config::{input::InputConfig, view::ViewConfig};

pub mod input;
pub mod view;

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct QBoyAppConfig {
    pub input: InputConfig,
    pub view: ViewConfig,
}
