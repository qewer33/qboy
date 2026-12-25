use web_sys::{
    AudioBufferSourceNode, AudioContext, AudioContextOptions, AudioContextState, GainNode,
};

const SAMPLE_RATE: f32 = 48_000.0; // 48 kHz
const MAX_QUEUED_SECONDS: f64 = (800.0 / SAMPLE_RATE as f64) * 3.0; // ~3 frames (~50ms)

pub struct Audio {
    ctx: AudioContext,
    gain: GainNode,
    next_time: f64,
}

impl Default for Audio {
    fn default() -> Self {
        let opts = AudioContextOptions::new();
        opts.set_sample_rate(SAMPLE_RATE);

        let ctx =
            AudioContext::new_with_context_options(&opts).expect("failed to create AudioContext");

        let gain = ctx.create_gain().unwrap();
        gain.gain().set_value(4.0); // set volume
        gain.connect_with_audio_node(&ctx.destination()).unwrap();

        Self {
            ctx,
            gain,
            next_time: 0.0,
        }
    }
}

impl Audio {
    pub fn suspend(&self) {
        if self.ctx.state() == AudioContextState::Running {
            let _ = self.ctx.suspend();
        }
    }

    pub fn resume(&self) {
        if self.ctx.state() == AudioContextState::Suspended {
            let _ = self.ctx.resume();
        }
    }

    pub fn push(&mut self, samples: Vec<f32>) {
        if samples.is_empty() {
            return;
        }

        // Browsers suspend AudioContext until a user clicks/types on the page
        if self.ctx.state() == AudioContextState::Suspended {
            let _ = self.ctx.resume();
            return;
        }

        let now = self.ctx.current_time();

        // snap cursor to now if playback falls behind
        if self.next_time < now {
            self.next_time = now;
        }

        // drop if 3 frames are queued
        if self.next_time - now > MAX_QUEUED_SECONDS {
            return;
        }

        // construct buffer
        let len = samples.len() as u32;
        let buffer = self.ctx.create_buffer(1, len, SAMPLE_RATE).unwrap();
        buffer.copy_to_channel(&samples, 0).unwrap();

        let source: AudioBufferSourceNode = self.ctx.create_buffer_source().unwrap();
        source.set_buffer(Some(&buffer));
        source.connect_with_audio_node(&self.gain).unwrap();
        source.start_with_when(self.next_time).unwrap();

        self.next_time += buffer.duration();
    }
}
