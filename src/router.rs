use std::f32::consts::PI;

pub struct Router {
    sample_rate: f32,
    phase: f32,
}

impl Router {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            phase: 0.0,
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        let freq = 440.0;
        let sample = (2.0 * PI * self.phase).sin();

        self.phase += freq / self.sample_rate;

        if self.phase >= 1.0 {
            self.phase -= 1.0
        }
        
        sample
    }
}