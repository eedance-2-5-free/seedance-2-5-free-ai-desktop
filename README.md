# seedance-2-5-free-ai-desktop

Directorial shot planner and job payload validator in **Rust** for **ByteDance Seedance 2.5** (`Jimeng AI` / `Dreamina` ecosystem)—enforcing **30-second single-pass** clip durations, **50 combined multimodal references** (up to 30 images, 10 video clips, and 10 audio tracks), joint **native audio-video** synthesis, and localized **region-edit** masks.

<p align="center">
<img width="1280" height="720" alt="image" src="https://github.com/user-attachments/assets/e3a5b325-ea31-497a-a15e-c8d18214d45b" />

  <img width="802" height="382" alt="image" src="https://github.com/user-attachments/assets/43f3f94f-67c1-4661-9b6c-4997b108759a" />

 
## 30-Second Timeline & 50-Asset Reference Budget

- **Asset Slot Validator (`src/director.rs`)** — caps multimodal workspace payloads to Seedance 2.5 ceilings (`<= 30` reference images, `<= 10` motion video clips, `<= 10` audio tracks, `<= 50` total) and checks single-pass clip bounds (`5..30s`).
- **Localized Region & 3D Camera Presets (`configs/seedance25_shot.toml`)** — stores camera blockout hints and targeted inpaint regions without forcing a full scene re-roll.
 <img width="739" height="415" alt="image" src="https://github.com/user-attachments/assets/834c8c96-0c62-4762-8382-b25756b2cb48" />


<img width="739" height="415" alt="image" src="https://github.com/user-attachments/assets/8ccabb3c-571a-4490-ae46-4e738f754b4a" />

```bash
cargo run -- --duration 30 --images 14 --videos 3 --audio 2 --native-audio
```

<p align="center">
<img width="1104" height="622" alt="image" src="https://github.com/user-attachments/assets/340cb753-a9d3-4674-872e-eaa5c10982d6" />

