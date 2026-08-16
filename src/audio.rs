use std::path::Path;

use macroquad::audio::{
    load_sound, load_sound_from_bytes, play_sound, play_sound_once, set_sound_volume,
    PlaySoundParams, Sound,
};

pub struct AudioSystem {
    music: Option<Sound>,
    collect: Option<Sound>,
    step: Option<Sound>,
    victory: Option<Sound>,
    menu: Option<Sound>,
    music_label: &'static str,
    music_enabled: bool,
    sfx_enabled: bool,
}

impl AudioSystem {
    pub async fn load() -> Self {
        let load = |bytes: &'static [u8]| async move { load_sound_from_bytes(bytes).await.ok() };
        let local_track = [
            "assets/music/taylor_swift.ogg",
            "assets/music/taylor_swift.wav",
        ]
        .into_iter()
        .find(|path| Path::new(path).exists());
        let (music, music_label) = if let Some(path) = local_track {
            (
                load_sound(path).await.ok(),
                "Taylor Swift (archivo local, no redistribuido)",
            )
        } else {
            (
                load(include_bytes!("../assets/audio/prism_theme.wav")).await,
                "Prism Theme (musica original CC0)",
            )
        };
        Self {
            music,
            collect: load(include_bytes!("../assets/audio/collect.wav")).await,
            step: load(include_bytes!("../assets/audio/step.wav")).await,
            victory: load(include_bytes!("../assets/audio/victory.wav")).await,
            menu: load(include_bytes!("../assets/audio/menu.wav")).await,
            music_label,
            music_enabled: true,
            sfx_enabled: true,
        }
    }

    pub fn start_music(&self) {
        if let Some(sound) = &self.music {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: if self.music_enabled { 0.34 } else { 0.0 },
                },
            );
        }
    }

    pub fn toggle_music(&mut self) {
        self.music_enabled = !self.music_enabled;
        if let Some(sound) = &self.music {
            set_sound_volume(sound, if self.music_enabled { 0.34 } else { 0.0 });
        }
    }

    pub fn toggle_sfx(&mut self) {
        self.sfx_enabled = !self.sfx_enabled;
    }

    pub fn music_enabled(&self) -> bool {
        self.music_enabled
    }

    pub fn sfx_enabled(&self) -> bool {
        self.sfx_enabled
    }

    pub fn music_label(&self) -> &'static str {
        self.music_label
    }

    pub fn collect(&self) {
        self.play(&self.collect);
    }

    pub fn step(&self) {
        self.play(&self.step);
    }

    pub fn victory(&self) {
        self.play(&self.victory);
    }

    pub fn menu(&self) {
        self.play(&self.menu);
    }

    fn play(&self, sound: &Option<Sound>) {
        if self.sfx_enabled {
            if let Some(sound) = sound {
                play_sound_once(sound);
            }
        }
    }
}
