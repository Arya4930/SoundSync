use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, StreamConfig};
use std::sync::{Arc, Mutex};

use crate::router::Router;

pub fn start_audio(devices: Vec<cpal::Device>) {
    let mut streams = Vec::new();

    let router = Arc::new(Mutex::new(Router::new(48000.0)));
    for device in devices {
        let config = device.default_output_config().unwrap();
        let sample_rate = config.sample_rate() as f32;

        let stream = match config.sample_format() {
            SampleFormat::F32 => build_stream::<f32>(&device, &config.into(), router.clone()),
            SampleFormat::I16 => build_stream::<i16>(&device, &config.into(), router.clone()),
            SampleFormat::U16 => build_stream::<u16>(&device, &config.into(), router.clone()),
            _ => panic!("Unsupported sample format"),
        };

        streams.push(stream.unwrap());
    }

    for stream in &streams {
        stream.play().unwrap();
    }

    std::thread::park();
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    router: Arc<Mutex<Router>>,
) -> Result<cpal::Stream, anyhow::Error>
where
    T: cpal::Sample + cpal::SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let name = device.name().unwrap_or("Unknown".into());

    println!(
        "Device: {} | sample_rate: {} | channels: {}",
        name,
        config.sample_rate,
        config.channels
    );

    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            let mut router = router.lock().unwrap();
            for frame in data.chunks_mut(channels) {
                let sample = router.next_sample();

                for out in frame {
                    *out = T::from_sample(sample);
                }
            }
        },
        move |err| {
            eprintln!("Stream error: {}", err);
        },
        None,
    )?;

    Ok(stream)
}
