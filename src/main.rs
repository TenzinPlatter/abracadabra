use std::{collections::BTreeMap, fs::OpenOptions, io::Write};

use hound;

use kazaam::{
    audio_processing::{interleaved_to_single_channel, process_audio},
    mic_utils::{connect_to_mic, should_use_default_mic},
    // song_utils::{SongInfo, save_song_to_db},
};

fn main() {
    // let info = SongInfo {
    //     uid: 1,
    //     name: String::from("Too late to turn back now"),
    //     artist: String::from("Cornelius Brother & Sister Rose"),
    //     mp3_path: String::from("assets/songs/too_late_to_turn_back_now.mp3"),
    // };

    // save_song_to_db(info).unwrap();

    get_user_input();
}

fn save_samples_as_wav(samples: &Vec<f32>, dest_fp: &str, sample_rate: u32, channels: u16) {
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(dest_fp, spec).unwrap();
    samples
        .iter()
        .for_each(|s| writer.write_sample(*s).unwrap());

    writer.finalize().unwrap();
}

fn get_user_input() {
    let bin_size: usize = 2048;
    let overlap = 0.8;

    let mic = connect_to_mic(should_use_default_mic());
    let mut samples: Vec<f32> = match mic.listen() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Recording error: {}", e);
            return;
        }
    };

    if mic.config.channels == 2 {
        samples = interleaved_to_single_channel(samples);
    }

    println!(
        "Channels: {} n_samples {}",
        mic.config.channels,
        samples.len()
    );

    save_samples_as_wav(
        &samples,
        "assets/recording.wav",
        mic.per_channel_sample_rate as u32,
        mic.config.channels,
    );
}
