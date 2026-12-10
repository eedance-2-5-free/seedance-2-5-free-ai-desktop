mod director;
use director::ShotRequest;

fn parse_u8(args: &[String], flag: &str, default: u8) -> u8 {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse::<u8>().ok())
        .unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let req = ShotRequest {
        duration_sec: parse_u8(&args, "--duration", 30),
        ref_images: parse_u8(&args, "--images", 12),
        ref_videos: parse_u8(&args, "--videos", 2),
        ref_audio: parse_u8(&args, "--audio", 2),
        native_audio_sync: args.iter().any(|a| a == "--native-audio"),
        region_edit_pass: args.iter().any(|a| a == "--region-edit"),
    };

    match req.validate() {
        Ok(()) => println!(
            "seedance-2.5 OK | duration={}s | refs={}i/{}v/{}a | native_audio={} | region_edit={}",
            req.duration_sec, req.ref_images, req.ref_videos, req.ref_audio,
            req.native_audio_sync, req.region_edit_pass
        ),
        Err(msg) => {
            eprintln!("seedance-2.5 ERROR: {}", msg);
            std::process::exit(1);
        }
    }
}
