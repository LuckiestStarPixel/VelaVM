//! A font for the scripts the bundled fonts don't cover: Chinese (the interface, iOS app names, and an iOS booting
//! before it has a system font of its own). One is taken from this computer's fonts at startup; the binary ships only
//! Latin, and a CJK font is 10–20 MB.
//!
//! The font is added as the last fallback of every family, so Latin keeps Inter's look. Point `PRISMOCEAN_FONT` at a
//! font file to use that one instead (with `PRISMOCEAN_FONT_INDEX` for a face inside a `.ttc`).

use eframe::egui::{
    self, FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A font file, and the face to use inside it.
struct SystemFont {
    path: PathBuf,
    index: u32,
    bytes: Vec<u8>,
}

/// Install the computer's Chinese font as a fallback for the interface, if it has one.
pub fn install_cjk(ctx: &egui::Context) {
    let Some(font) = load() else {
        prismocean_core::app_log!("no Chinese font found on this computer; Chinese text shows as boxes");
        return;
    };
    prismocean_core::app_log!("Chinese font: {} (face {})", font.path.display(), font.index);
    let data = FontData::from_blob(Arc::new(font.bytes), font.index);
    let families = [FontFamily::Proportional, FontFamily::Monospace, super::theme::medium(), super::theme::semibold()]
        .into_iter()
        .map(|family| InsertFontFamily { family, priority: FontPriority::Lowest })
        .collect();
    // Appended after everything else already registered, so a character with a Latin glyph (a full-width space, an
    // accented letter) still comes from Inter.
    ctx.add_font(FontInsert::new("system-cjk", data, families));
}

fn load() -> Option<SystemFont> {
    if let Some(path) = std::env::var_os("PRISMOCEAN_FONT").map(PathBuf::from) {
        let index = std::env::var("PRISMOCEAN_FONT_INDEX").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        return open(&path, index).map(|bytes| SystemFont { path, index, bytes });
    }
    candidates().into_iter().find_map(|(path, index)| {
        let bytes = open(&path, index)?;
        Some(SystemFont { path, index, bytes })
    })
}

fn open(path: &Path, index: u32) -> Option<Vec<u8>> {
    // A `.ttc` with several faces is only opened for a face inside it; `egui` would otherwise draw nothing.
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    if index > 0 && !is_collection(&bytes) {
        return None;
    }
    Some(bytes)
}

/// A `.ttc`/`.otc`: "ttcf" at the start.
fn is_collection(bytes: &[u8]) -> bool {
    bytes.starts_with(b"ttcf")
}

/// The fonts this system is likely to have, best first: a modern Chinese face, then whatever else.
fn candidates() -> Vec<(PathBuf, u32)> {
    let mut list = Vec::new();
    #[cfg(windows)]
    {
        let fonts = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let fonts = fonts.join("Fonts");
        let names: [(&str, u32); 6] = [
            ("msyh.ttc", 0),   // Microsoft YaHei
            ("msyhbd.ttc", 0), // Microsoft YaHei Bold
            ("Deng.ttf", 0),   // DengXian
            ("simhei.ttf", 0), // SimHei
            ("simsun.ttc", 0), // SimSun
            ("msyhl.ttc", 0),  // Microsoft YaHei Light
        ];
        for (name, index) in names {
            list.push((fonts.join(name), index));
        }
    }
    #[cfg(target_os = "macos")]
    {
        for (path, index) in [
            ("/System/Library/Fonts/PingFang.ttc", 0),
            ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
            ("/System/Library/Fonts/STHeiti Light.ttc", 0),
            ("/Library/Fonts/Arial Unicode.ttf", 0),
        ] {
            list.push((PathBuf::from(path), index));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for (path, index) in [
            ("/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf", 0),
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
            ("/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc", 2),
            ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
            ("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc", 0),
            ("/usr/share/fonts/opentype/source-han-sans/SourceHanSansSC-Regular.otf", 0),
            ("/usr/share/fonts/truetype/arphic/uming.ttc", 0),
        ] {
            list.push((PathBuf::from(path), index));
        }
        // Distribution layouts vary; the generic names are usually symlinks.
        for path in [
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ] {
            list.push((PathBuf::from(path), 2));
        }
    }
    list
}
