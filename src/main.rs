// Pine Music Player - native desktop app (no Electron, no Chromium/WebView).
// Ported from the Scratch / TurboWarp project "Pine Music Player" v1.1.2.
//
// Scratch features kept:
//   * import songs from disk (Scratch used a file picker; here: "Add Songs")
//   * play / pause / stop / previous / next
//   * volume 0-100 with -/+ buttons and arrow keys
//   * loop toggle (Scratch "LOOP" variable)
//   * current track name and track counter
//   * auto-advance to the next song when one ends
//   * keyboard: Space = play/pause, Left/Right = previous/next,
//               Up/Down = volume up/down, Delete = remove selected song
//   * help window (the Scratch "Music Help" list)

use eframe::egui;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

const APP_NAME: &str = "Pine Music Player";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

struct Track {
    path: PathBuf,
    title: String,
}

struct PineApp {
    // Audio output must stay alive for as long as we play.
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,

    tracks: Vec<Track>,
    current: Option<usize>,
    selected: Option<usize>,
    playing: bool,
    looping: bool,
    volume: u8, // 0..=100 like the Scratch "Volume" variable
    status: String,
    show_help: bool,
}

impl PineApp {
    fn new() -> Self {
        let (stream, handle, status) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h), "Ready. Click \"Add Songs\" to start.".to_string()),
            Err(e) => (None, None, format!("No audio output found: {e}")),
        };
        let mut app = Self {
            _stream: stream,
            handle,
            sink: None,
            tracks: Vec::new(),
            current: None,
            selected: None,
            playing: false,
            looping: true,
            volume: 85,
            status,
            show_help: false,
        };
        app.apply_volume();
        app
    }

    fn apply_volume(&mut self) {
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume as f32 / 100.0);
        }
    }

    fn add_songs(&mut self) {
        let files = rfd::FileDialog::new()
            .add_filter("Audio", &["mp3", "wav", "ogg", "flac"])
            .set_title("Choose songs")
            .pick_files();
        if let Some(files) = files {
            let count = files.len();
            for path in files {
                let title = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Unknown".into());
                self.tracks.push(Track { path, title });
            }
            self.status = format!("Added {count} song(s).");
        }
    }

    fn remove_selected(&mut self) {
        let Some(idx) = self.selected else { return };
        if idx >= self.tracks.len() {
            return;
        }
        if self.current == Some(idx) {
            self.stop();
            self.current = None;
        } else if let Some(cur) = self.current {
            if cur > idx {
                self.current = Some(cur - 1);
            }
        }
        self.tracks.remove(idx);
        self.selected = if self.tracks.is_empty() {
            None
        } else {
            Some(idx.min(self.tracks.len() - 1))
        };
    }

    fn play_index(&mut self, idx: usize) {
        if idx >= self.tracks.len() {
            return;
        }
        let Some(handle) = &self.handle else {
            self.status = "No audio output available.".into();
            return;
        };
        let path = self.tracks[idx].path.clone();
        let file = match File::open(&path) {
            Ok(f) => f,
            Err(e) => {
                self.status = format!("Cannot open file: {e}");
                return;
            }
        };
        let source = match Decoder::new(BufReader::new(file)) {
            Ok(s) => s,
            Err(e) => {
                self.status = format!("Cannot play this file: {e}");
                return;
            }
        };
        if let Some(old) = self.sink.take() {
            old.stop();
        }
        match Sink::try_new(handle) {
            Ok(sink) => {
                sink.set_volume(self.volume as f32 / 100.0);
                sink.append(source);
                sink.play();
                self.sink = Some(sink);
                self.current = Some(idx);
                self.selected = Some(idx);
                self.playing = true;
                self.status = format!("Playing: {}", self.tracks[idx].title);
            }
            Err(e) => self.status = format!("Audio error: {e}"),
        }
    }

    fn toggle_play(&mut self) {
        match (&self.sink, self.playing) {
            (Some(sink), true) => {
                sink.pause();
                self.playing = false;
                self.status = "Paused.".into();
            }
            (Some(sink), false) => {
                sink.play();
                self.playing = true;
                self.status = "Playing.".into();
            }
            (None, _) => {
                let idx = self.selected.or(Some(0)).filter(|&i| i < self.tracks.len());
                match idx {
                    Some(i) => self.play_index(i),
                    None => self.status = "Add some songs first.".into(),
                }
            }
        }
    }

    fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.playing = false;
        self.status = "Stopped.".into();
    }

    fn next(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let next = match self.current {
            Some(i) if i + 1 < self.tracks.len() => i + 1,
            Some(_) if self.looping => 0,
            Some(_) => {
                self.stop();
                return;
            }
            None => 0,
        };
        self.play_index(next);
    }

    fn previous(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let prev = match self.current {
            Some(i) if i > 0 => i - 1,
            Some(_) if self.looping => self.tracks.len() - 1,
            _ => 0,
        };
        self.play_index(prev);
    }

    fn change_volume(&mut self, delta: i16) {
        let v = (self.volume as i16 + delta).clamp(0, 100) as u8;
        self.volume = v;
        self.apply_volume();
    }

    // Called every frame: detects a finished song and advances.
    fn check_finished(&mut self) {
        if !self.playing {
            return;
        }
        let finished = self.sink.as_ref().map(|s| s.empty()).unwrap_or(false);
        if finished {
            if let Some(i) = self.current {
                if i + 1 < self.tracks.len() || self.looping {
                    self.next();
                } else {
                    self.playing = false;
                    self.status = "Finished.".into();
                }
            }
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (space, left, right, up, down, delete) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::Delete),
            )
        });
        if space {
            self.toggle_play();
        }
        if left {
            self.previous();
        }
        if right {
            self.next();
        }
        if up {
            self.change_volume(5);
        }
        if down {
            self.change_volume(-5);
        }
        if delete {
            self.remove_selected();
        }
    }
}

impl eframe::App for PineApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_finished();
        self.handle_keys(ctx);
        // Keep polling so that end-of-song is noticed even when idle.
        ctx.request_repaint_after(Duration::from_millis(200));

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading(APP_NAME);
                ui.label(format!("v{APP_VERSION}"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Help").clicked() {
                        self.show_help = !self.show_help;
                    }
                });
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("controls").show(ctx, |ui| {
            ui.add_space(6.0);
            let now = self
                .current
                .and_then(|i| self.tracks.get(i))
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "No song selected".into());
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(now).size(18.0).strong());
                let counter = match self.current {
                    Some(i) => format!("Track {} of {}", i + 1, self.tracks.len()),
                    None => format!("{} song(s) in list", self.tracks.len()),
                };
                ui.label(counter);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(ui.available_width() / 2.0 - 180.0);
                if ui.button("⏮ Prev").clicked() {
                    self.previous();
                }
                let label = if self.playing { "⏸ Pause" } else { "▶ Play" };
                if ui.button(label).clicked() {
                    self.toggle_play();
                }
                if ui.button("⏹ Stop").clicked() {
                    self.stop();
                }
                if ui.button("⏭ Next").clicked() {
                    self.next();
                }
                ui.checkbox(&mut self.looping, "Loop");
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Volume");
                if ui.button("-").clicked() {
                    self.change_volume(-5);
                }
                let mut v = self.volume;
                let slider = egui::Slider::new(&mut v, 0..=100).show_value(true);
                if ui.add(slider).changed() {
                    self.volume = v;
                    self.apply_volume();
                }
                if ui.button("+").clicked() {
                    self.change_volume(5);
                }
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new(&self.status).italics());
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("➕ Add Songs").clicked() {
                    self.add_songs();
                }
                if ui
                    .add_enabled(self.selected.is_some(), egui::Button::new("🗑 Remove"))
                    .clicked()
                {
                    self.remove_selected();
                }
                if ui.button("Clear list").clicked() {
                    self.stop();
                    self.tracks.clear();
                    self.current = None;
                    self.selected = None;
                    self.status = "List cleared.".into();
                }
            });
            ui.separator();

            if self.tracks.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label("Drop songs here or click \"Add Songs\".\n(MP3, WAV, OGG, FLAC)");
                });
                return;
            }

            let mut to_play: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, track) in self.tracks.iter().enumerate() {
                    let is_current = self.current == Some(i);
                    let text = format!("{:>3}.  {}", i + 1, track.title);
                    let mut rich = egui::RichText::new(text);
                    if is_current {
                        rich = rich.strong().color(egui::Color32::from_rgb(46, 139, 87));
                    }
                    let resp = ui.selectable_label(self.selected == Some(i), rich);
                    if resp.clicked() {
                        self.selected = Some(i);
                    }
                    if resp.double_clicked() {
                        to_play = Some(i);
                    }
                }
            });
            if let Some(i) = to_play {
                self.play_index(i);
            }
        });

        // Drag & drop audio files into the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .filter(|p| is_audio(p))
                .collect()
        });
        if !dropped.is_empty() {
            let n = dropped.len();
            for path in dropped {
                let title = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Unknown".into());
                self.tracks.push(Track { path, title });
            }
            self.status = format!("Added {n} song(s) by drag & drop.");
        }

        if self.show_help {
            egui::Window::new("Help")
                .open(&mut self.show_help)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Add songs with \"Add Songs\" or drag them into the window.");
                    ui.label("Double-click a song to play it.");
                    ui.separator();
                    ui.label("Space: play / pause");
                    ui.label("Left / Right: previous / next song");
                    ui.label("Up / Down: volume up / down");
                    ui.label("Delete: remove selected song");
                });
        }
    }
}

fn is_audio(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("mp3") | Some("wav") | Some("ogg") | Some("flac")
    )
}

fn main() -> eframe::Result<()> {
    let icon = egui::IconData::default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([620.0, 560.0])
            .with_min_inner_size([460.0, 420.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(PineApp::new()))),
    )
}
