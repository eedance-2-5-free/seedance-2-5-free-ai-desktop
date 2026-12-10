#[derive(Debug, Clone)]
pub struct ShotRequest {
    pub duration_sec: u8,
    pub ref_images: u8,
    pub ref_videos: u8,
    pub ref_audio: u8,
    pub native_audio_sync: bool,
    pub region_edit_pass: bool,
}

impl ShotRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.duration_sec < 5 || self.duration_sec > 30 {
            return Err(format!(
                "duration {}s outside Seedance 2.5 single-pass range (5..30s)",
                self.duration_sec
            ));
        }
        if self.ref_images > 30 {
            return Err("ref_images exceeds Seedance 2.5 ceiling of 30".into());
        }
        if self.ref_videos > 10 {
            return Err("ref_videos exceeds Seedance 2.5 ceiling of 10".into());
        }
        if self.ref_audio > 10 {
            return Err("ref_audio exceeds Seedance 2.5 ceiling of 10".into());
        }
        let total = self.ref_images as u16 + self.ref_videos as u16 + self.ref_audio as u16;
        if total > 50 {
            return Err(format!("total multimodal references {} exceeds 50-asset workspace limit", total));
        }
        Ok(())
    }
}
