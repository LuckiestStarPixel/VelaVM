//! Settings: grouped cards like the Android app's settings screen.
use super::i18n::{tr, trf};
use super::{App, Dialog, Page, icons, overlay, theme, widgets};
use eframe::egui::{self, RichText, Ui};
use prismocean_model::session::Phase;
use prismocean_model::settings::{Corner, Language, OverlayGraph, OverlayLevel, Scaling, Style, Theme};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(18.0);
        let width = (ui.available_width() - 48.0).clamp(200.0, 640.0);
        let margin = ((ui.available_width() - width) / 2.0).max(24.0);
        egui::Frame::new().inner_margin(egui::Margin::symmetric(margin as i8, 0)).show(ui, |ui| {
            ui.set_max_width(width);
            if widgets::nav_bar(ui, &p, tr!("Settings"), "", tr!("Back")) {
                app.page = Page::Device;
            }
            ui.add_space(10.0);
            let before = app.model.settings.clone();
            let recording = app.model.recording_status();
            let running = app.model.session.as_ref().is_some_and(|s| matches!(s.phase, Phase::Running));
            let mut toggle_recording = false;
            let exporting = app.model.exporting_logs();
            let mut export_logs = false;
            let mut open_ipad_size = false;
            let ipad_summary = super::ipad_size::summary(app);
            let settings = &mut app.model.settings;

            widgets::section(ui, &p, tr!("Display"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(ui, &p, icons::SUN, tr!("Theme"), "", |ui| {
                    widgets::segmented(
                        ui,
                        &p,
                        &mut settings.theme,
                        &[(Theme::System, tr!("System")), (Theme::Dark, tr!("Dark")), (Theme::Light, tr!("Light"))],
                    );
                });
                widgets::setting_row(
                    ui,
                    &p,
                    icons::CHECK_CIRCLE,
                    tr!("Style"),
                    tr!("Glossy iOS 6 controls, or the flat iOS 7 look"),
                    |ui| {
                        widgets::segmented(
                            ui,
                            &p,
                            &mut settings.style,
                            &[(Style::Skeuomorphic, tr!("Skeuomorphic")), (Style::Flat, tr!("Flat"))],
                        );
                    },
                );
                widgets::setting_row(ui, &p, icons::GLOBE, tr!("Language"), "", |ui| {
                    widgets::segmented(
                        ui,
                        &p,
                        &mut settings.language,
                        &[
                            (Language::System, tr!("System")),
                            (Language::English, tr!("English")),
                            (Language::Chinese, tr!("简体中文")),
                        ],
                    );
                });
                widgets::setting_row(
                    ui,
                    &p,
                    icons::MONITOR,
                    tr!("Screen scaling"),
                    tr!("Smooth blends pixels; Sharp keeps them crisp"),
                    |ui| {
                        widgets::segmented(
                            ui,
                            &p,
                            &mut settings.scaling,
                            &[(Scaling::Smooth, tr!("Smooth")), (Scaling::Sharp, tr!("Sharp"))],
                        );
                    },
                );
                widgets::setting_row(
                    ui,
                    &p,
                    icons::PHONE,
                    tr!("Show the device"),
                    tr!("Draw the iPod, iPhone or iPad around its screen"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.device_frame);
                    },
                );
                widgets::setting_row(
                    ui,
                    &p,
                    icons::MAGNIFYING_PLUS,
                    tr!("Screen size"),
                    tr!("Ctrl with the scroll wheel, or Ctrl + and Ctrl -"),
                    |ui| {
                        let zoom = &mut settings.screen_zoom;
                        // The row lays its controls out from the right, so the bigger one is added first.
                        if widgets::tonal(ui, &p, "+").clicked() {
                            *zoom = (*zoom + 0.1).clamp(0.5, 2.5);
                        }
                        ui.label(
                            RichText::new(format!("{}%", (*zoom * 100.0).round() as i32))
                                .font(theme::label())
                                .color(p.on_surface_variant),
                        );
                        if widgets::tonal(ui, &p, "−").clicked() {
                            *zoom = (*zoom - 0.1).clamp(0.5, 2.5);
                        }
                    },
                );
                widgets::setting_row(ui, &p, super::ipad_size::TABLET, tr!("iPad size"), ipad_summary, |ui| {
                    if widgets::tonal(ui, &p, tr!("Open")).clicked() {
                        open_ipad_size = true;
                    }
                });
                widgets::setting_row(
                    ui,
                    &p,
                    icons::PAUSE,
                    tr!("Pause when minimized"),
                    tr!("Resumes when the window comes back"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.pause_when_hidden);
                    },
                );
            });

            widgets::section(ui, &p, tr!("Controls"));
            widgets::card(ui, &p, |ui| {
                #[cfg(target_os = "macos")]
                let mouse = tr!("Click to tap; Option-drag pinches or rotates, Option-Shift-drag moves two fingers. Typing types into the guest. Ctrl+H is Home, Ctrl+P Sleep/Wake, Ctrl+plus and Ctrl+minus the volume");
                #[cfg(not(target_os = "macos"))]
                let mouse = tr!("Click to tap; Alt-drag pinches or rotates, Alt+Shift-drag moves two fingers. Typing types into the guest. Ctrl+H is Home, Ctrl+P Sleep/Wake, Ctrl+plus and Ctrl+minus the volume");
                widgets::setting_row(ui, &p, icons::INFO, tr!("Mouse and keyboard"), mouse, |_| {});
                let mut open_controller = false;
                widgets::setting_row(
                    ui,
                    &p,
                    super::controller::GAME_CONTROLLER,
                    tr!("Controllers and key bindings"),
                    tr!("Play with a game controller or keys: taps, on-screen sticks, a pointer, tilt and the controller's motion"),
                    |ui| {
                        if widgets::tonal(ui, &p, tr!("Open")).clicked() {
                            open_controller = true;
                        }
                    },
                );
                if open_controller {
                    app.controller.open = true;
                }
                widgets::setting_row(
                    ui,
                    &p,
                    icons::KEYBOARD,
                    tr!("Tilt with the arrow keys"),
                    tr!("Rocks the device toward the left or right arrow and tips it with up and down, for games you steer by tilting"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.tilt);
                    },
                );
            });

            widgets::section(ui, &p, tr!("Audio"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(
                    ui,
                    &p,
                    icons::HEADPHONES,
                    tr!("Headphones plugged in"),
                    tr!("Stereo sound, as through the headphone jack; off plays through the device's speaker. Applies the next time the device starts"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.headphones);
                        if widgets::icon_button(ui, &p, icons::INFO, tr!("About this setting")).clicked() {
                            app.dialog = Some(Dialog::Headphones);
                        }
                    },
                );
                widgets::setting_row(ui, &p, icons::VOLUME_UP, tr!("Mute"), tr!("Silence the device without pausing it"), |ui| {
                    widgets::switch(ui, &p, &mut settings.muted);
                });
                widgets::setting_row(
                    ui,
                    &p,
                    icons::MICROPHONE,
                    tr!("Microphone"),
                    tr!("iOS apps can record from this computer's microphone. It is only on while an app is recording. iPhone 4, iPod touch 4G and iPad"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.microphone);
                    },
                );
            });

            widgets::section(ui, &p, tr!("Performance"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(
                    ui,
                    &p,
                    icons::GAUGE,
                    tr!("Fewer pauses when apps open"),
                    tr!("The emulator keeps its translated code when an iOS app opens instead of clearing it, so apps open with fewer stalls. Games may run up to about 5% slower. Applies the next time the device starts"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.fewer_app_pauses);
                    },
                );
            });

            widgets::section(ui, &p, tr!("Connection"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(ui, &p, icons::GLOBE, tr!("Network"), &settings.network.summary(), |ui| {
                    if widgets::tonal(ui, &p, tr!("Open")).clicked() {
                        app.page = Page::Network;
                    }
                });
            });

            widgets::section(ui, &p, tr!("Performance overlay"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(ui, &p, icons::CHART, tr!("Detail"), "", |ui| {
                    widgets::segmented(
                        ui,
                        &p,
                        &mut settings.overlay,
                        &[
                            (OverlayLevel::Off, tr!("Off")),
                            (OverlayLevel::Fps, tr!("FPS")),
                            (OverlayLevel::Basic, tr!("Basic")),
                            (OverlayLevel::Full, tr!("Full")),
                        ],
                    );
                });
                if settings.overlay != OverlayLevel::Off {
                    egui::Frame::new().inner_margin(egui::Margin { left: 30, right: 4, top: 4, bottom: 8 }).show(ui, |ui| {
                        overlay::preview(ui, settings, app.model.session.as_ref());
                    });
                    widgets::setting_row(ui, &p, icons::CHART, tr!("Graph"), "", |ui| {
                        widgets::segmented(
                            ui,
                            &p,
                            &mut settings.overlay_graph,
                            &[(OverlayGraph::FrameTime, tr!("Frame time")), (OverlayGraph::FrameRate, tr!("Frame rate"))],
                        );
                    });
                    widgets::setting_row(ui, &p, icons::MONITOR, tr!("Position"), "", |ui| {
                        widgets::segmented(
                            ui,
                            &p,
                            &mut settings.overlay_corner,
                            &[
                                (Corner::TopLeft, "↖"),
                                (Corner::TopRight, "↗"),
                                (Corner::BottomLeft, "↙"),
                                (Corner::BottomRight, "↘"),
                            ],
                        );
                    });
                    widgets::setting_row(ui, &p, icons::SUN, tr!("Background"), "", |ui| {
                        ui.add(egui::Slider::new(&mut settings.overlay_opacity, 0.0..=0.9).show_value(false));
                    });
                    widgets::setting_row(
                        ui,
                        &p,
                        icons::PHONE,
                        tr!("Show in device view"),
                        tr!("Otherwise only in full screen"),
                        |ui| {
                            widgets::switch(ui, &p, &mut settings.overlay_in_device_view);
                        },
                    );
                }
            });

            widgets::section(ui, &p, tr!("Diagnostics"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(
                    ui,
                    &p,
                    icons::CHART,
                    tr!("Inspect button"),
                    tr!("Adds the frame inspector to the controls"),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.inspect_button);
                    },
                );
                widgets::setting_row(
                    ui,
                    &p,
                    icons::CPU,
                    tr!("Detailed frame timing"),
                    tr!("Shows where each frame's time went in the frame inspector. Costs a few percent of speed."),
                    |ui| {
                        widgets::switch(ui, &p, &mut settings.detailed_timing);
                    },
                );
                if !settings.detailed_timing {
                    let status = &recording;
                    let (title, detail) = match status {
                        Some(s) => (tr!("Stop profile recording"), s.as_str()),
                        None => (
                            tr!("Record a profile"),
                            tr!("Capture engine timing for the app on screen, for tools/perf/profile.py"),
                        ),
                    };
                    widgets::setting_row(ui, &p, icons::CLOCK, title, detail, |ui| {
                        let label = if status.is_some() { tr!("Stop") } else { tr!("Record") };
                        if widgets::tonal_enabled(ui, &p, label, running || status.is_some()).clicked() {
                            toggle_recording = true;
                        }
                    });
                    if status.is_some() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                    }
                }
                widgets::setting_row(
                    ui,
                    &p,
                    icons::DOWNLOAD,
                    tr!("Export logs"),
                    tr!("Saves PrismOcean's logs and a summary of this computer as a zip, to attach to a problem report"),
                    |ui| {
                        export_logs = widgets::tonal_enabled(
                            ui,
                            &p,
                            if exporting { tr!("Saving…") } else { tr!("Export") },
                            !exporting,
                        )
                        .clicked();
                    },
                );
                widgets::setting_row(ui, &p, icons::FILE, tr!("Log folder"), tr!("Where PrismOcean keeps its logs"), |ui| {
                    if widgets::tonal(ui, &p, tr!("Open folder")).clicked() {
                        let dir = app.model.dirs.logs();
                        let _ = std::fs::create_dir_all(&dir);
                        open_path(&dir);
                    }
                });
            });

            let session_active = app.model.session_active();
            let selected = app.model.selected().cloned();
            widgets::section(ui, &p, tr!("Device"));
            widgets::card(ui, &p, |ui| {
                let row = app.model.dirs.root.display().to_string();
                widgets::setting_row(ui, &p, icons::FILE, tr!("Data folder"), &row, |ui| {
                    if widgets::tonal(ui, &p, tr!("Change…")).clicked() {
                        if let Some(dir) = rfd::FileDialog::new()
                            .set_title(tr!("Choose the data folder"))
                            .pick_folder()
                        {
                            match prismocean_core::paths::set_data_location(Some(&dir)) {
                                Ok(()) => {
                                    app.data_note = Some(trf!(
                                        "Devices and settings will move to {} the next time PrismOcean starts",
                                        dir.display()
                                    ))
                                }
                                Err(e) => app.data_note = Some(trf!("Couldn't remember the folder: {e}", e = e)),
                            }
                        }
                    }
                });
                if let Some(note) = app.data_note.clone() {
                    ui.label(widgets::muted(&p, note).size(12.0));
                    if widgets::text_button(ui, &p, tr!("Use the default folder")).clicked() {
                        match prismocean_core::paths::set_data_location(None) {
                            Ok(()) => app.data_note = None,
                            Err(e) => app.data_note = Some(trf!("Couldn't remember the folder: {e}", e = e)),
                        }
                    }
                }
                if let Some(device) = &selected {
                    widgets::setting_row(
                        ui,
                        &p,
                        icons::RECOVER,
                        tr!("Recover retained state"),
                        tr!("Cold boot the selected device with its data as it was left"),
                        |ui| {
                            if widgets::tonal_enabled(ui, &p, tr!("Recover"), !session_active).clicked() {
                                app.model.start(true);
                                app.page = Page::Device;
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        &p,
                        icons::PACKAGE,
                        tr!("Update guest tools"),
                        &trf!("Install a newer .itpack into {}; it applies at the next start", device.name),
                        |ui| {
                            if widgets::tonal_enabled(ui, &p, tr!("Choose"), !session_active).clicked() {
                                if let Some(file) = rfd::FileDialog::new()
                                    .set_title(tr!("Choose guest tools"))
                                    .add_filter(tr!("Guest tools"), &["itpack"])
                                    .pick_file()
                                {
                                    app.model.update_guest_tools(&file);
                                }
                            }
                        },
                    );
                }
            });

            widgets::section(ui, &p, tr!("About"));
            widgets::card(ui, &p, |ui| {
                widgets::setting_row(
                    ui,
                    &p,
                    icons::INFO,
                    &format!("PrismOcean {}", env!("CARGO_PKG_VERSION")),
                    tr!("Free software under the GNU GPL, version 2 or later"),
                    |ui| {
                        if widgets::tonal(ui, &p, tr!("Source code")).clicked() {
                            open_path(std::path::Path::new("https://github.com/LuckiestStarPixel/PrismOcean"));
                        }
                    },
                );
                widgets::setting_row(
                    ui,
                    &p,
                    icons::FILE,
                    tr!("Open source licenses"),
                    tr!("The components PrismOcean includes and their licenses"),
                    |ui| {
                        if widgets::tonal(ui, &p, tr!("View")).clicked() {
                            app.page = Page::Licenses;
                        }
                    },
                );
            });
            ui.add_space(28.0);

            if open_ipad_size {
                super::ipad_size::open(app);
            }
            if export_logs {
                super::save_logs(app);
            }
            if toggle_recording {
                app.model.toggle_recording();
            }
            if app.model.settings != before {
                let muted_changed = app.model.settings.muted != before.muted;
                let microphone_changed = app.model.settings.microphone != before.microphone;
                app.model.save_settings();
                if muted_changed {
                    let muted = app.model.settings.muted;
                    app.model.set_muted(muted);
                }
                if microphone_changed {
                    let on = app.model.settings.microphone;
                    app.model.set_microphone(on);
                }
            }
        });
    });
}

/// Open a folder or link with the desktop's default handler.
pub fn open_path(path: &std::path::Path) {
    #[cfg(target_os = "linux")]
    let program = "xdg-open";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(windows)]
    let program = "explorer";
    let _ = std::process::Command::new(program).arg(path).spawn();
}
