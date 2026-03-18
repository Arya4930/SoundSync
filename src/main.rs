mod audio_engine;
mod router;

use cpal::traits::{DeviceTrait, HostTrait};
use std::io;

fn main() {
    let host = cpal::default_host();

    let devices: Vec<_> = host.output_devices().unwrap().collect();

    println!("Available output devices:\n");

    for (i, device) in devices.iter().enumerate() {
        let name = device.name().unwrap_or("Unknown".into());
        println!("{}: {}", i, name);
    }

    println!("\nEnter device numbers separated by comma (example: 0,2):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let selected: Vec<_> = input
        .trim()
        .split(',')
        .filter_map(|s| s.trim().parse::<usize>().ok())
        .filter_map(|i| devices.get(i))
        .cloned()
        .collect();

    println!("\nSelected {} device(s)", selected.len());

    audio_engine::start_audio(selected);
}
