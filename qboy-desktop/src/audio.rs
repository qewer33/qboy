use rodio::{MixerDeviceSink, Player, buffer::SamplesBuffer};
use std::num::NonZero;

pub struct Audio {
    player: Player,
    _sink: MixerDeviceSink,
}

impl Default for Audio {
    fn default() -> Self {
        let sink =
            rodio::DeviceSinkBuilder::open_default_sink().expect("failed to open audio output");
        let player = Player::connect_new(&sink.mixer());
        player.set_volume(0.2); // raw square waves are loud asf

        Self {
            player,
            _sink: sink,
        }
    }
}

impl Audio {
    pub fn push(&self, samples: Vec<f32>) {
        if samples.is_empty() {
            return;
        }
        // drop if too many frames are queued
        if self.player.len() > 3 {
            return;
        }
        let buf = SamplesBuffer::new(
            NonZero::new(1).unwrap(),      // mono
            NonZero::new(48_000).unwrap(), // sample rate
            samples,
        );
        self.player.append(buf);
    }
}
