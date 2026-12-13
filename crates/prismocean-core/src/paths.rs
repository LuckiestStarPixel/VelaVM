//! Where the app keeps its data and finds its bundled resources.
use std::path::{Path, PathBuf};

/// The app's data folder, in this order: `PRISMOCEAN_DATA`; the folder the user chose in Settings › Device › Data
/// folder (`data-location.txt` in the app's settings folder); `data` beside the program (the portable default, so an
/// unpacked copy keeps its devices with it); the per-user folder used before that (`%LOCALAPPDATA%\PrismOcean\App`,
/// `~/.local/share/PrismOcean`, `~/Library/Application Support/PrismOcean`) when it already holds devices, or when the
/// folder beside the program can't be written (a program installed into Program Files). A folder left by an earlier
/// build under the old name (`LightTouch`) is used when the new one does not exist yet, so prepared devices carry over.
pub fn data_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("PRISMOCEAN_DATA") {
        return PathBuf::from(dir);
    }
    if let Some(chosen) = data_location() {
        return chosen;
    }
    let beside = exe_dir().join("data");
    if !beside.exists() {
        let user = per_user_root();
        // An earlier build kept its data in the per-user folder: bring it over, so devices carry on from there.
        if user.exists() {
            if let Some(parent) = beside.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::rename(&user, &beside);
        }
    }
    if beside.exists() {
        return beside;
    }
    if std::fs::create_dir_all(&beside).is_ok() {
        // A new copy keeps its data beside itself.
        return beside;
    }
    per_user_root()
}

/// `data` beside the program: where an unpacked copy keeps its devices.
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The per-user folder used by builds that kept data away from the program.
#[cfg(windows)]
fn per_user_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(home);
    prefer(base.join("PrismOcean").join("App"), base.join("LightTouch").join("App"))
}

#[cfg(target_os = "linux")]
fn per_user_root() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".local/share"));
    prefer(base.join("PrismOcean"), base.join("LightTouch"))
}

#[cfg(target_os = "macos")]
fn per_user_root() -> PathBuf {
    let base = home().join("Library/Application Support");
    prefer(base.join("PrismOcean"), base.join("LightTouch"))
}

/// The file that remembers a data folder chosen in Settings. It lives in the per-user folder, which stays put when
/// the program is moved (and is writable even when the program folder is not).
pub fn data_location_file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| home());
    base.join("PrismOcean").join("data-location.txt")
}

/// The folder chosen in Settings › Device › Data folder, if one was.
pub fn data_location() -> Option<PathBuf> {
    let text = std::fs::read_to_string(data_location_file()).ok()?;
    let line = text.lines().next()?.trim().to_string();
    if line.is_empty() {
        return None;
    }
    let path = PathBuf::from(line);
    path.is_absolute().then_some(path)
}

/// Remember a data folder (`Some`), or go back to the default (`None`).
pub fn set_data_location(dir: Option<&Path>) -> std::io::Result<()> {
    let file = data_location_file();
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match dir {
        Some(dir) => std::fs::write(&file, format!("{}\n", dir.display())),
        None => match std::fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        },
    }
}

/// The new folder, unless only the one from before the rename exists.
fn prefer(current: PathBuf, legacy: PathBuf) -> PathBuf {
    if !current.exists() && legacy.exists() { legacy } else { current }
}

#[cfg(not(windows))]
fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Folders inside the data root.
#[derive(Debug, Clone)]
pub struct DataDirs {
    pub root: PathBuf,
}

impl DataDirs {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    /// The device library (records with their bases, state and assets).
    pub fn library(&self) -> PathBuf {
        self.root.join("library")
    }
    pub fn settings(&self) -> PathBuf {
        self.root.join("settings.json")
    }
    /// Downloaded IPSWs, kept until a preparation succeeds.
    pub fn downloads(&self) -> PathBuf {
        self.root.join("downloads")
    }
    /// Preparation jobs. On the library's filesystem so finished output is moved in, not copied.
    pub fn prepared(&self) -> PathBuf {
        self.library().join(".prepared")
    }
    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }
    /// Per-device guest USB pairing records.
    pub fn pairing(&self, record: &str) -> PathBuf {
        self.root.join("pairing").join(record)
    }
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }
    /// Detailed frame timing captures.
    pub fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }
    /// Per-device guest web proxy identities (`network/<record id>`, owner-only).
    pub fn network(&self) -> PathBuf {
        self.root.join("network")
    }
    /// Frame inspector reports.
    pub fn reports(&self) -> PathBuf {
        self.root.join("reports")
    }
    pub fn screenshots(&self) -> PathBuf {
        pictures_dir().join("PrismOcean")
    }
}

fn pictures_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        // Honour xdg-user-dirs when it is configured.
        let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"));
        if let Ok(text) = std::fs::read_to_string(config.join("user-dirs.dirs")) {
            for line in text.lines() {
                if let Some(value) = line.strip_prefix("XDG_PICTURES_DIR=") {
                    let value = value.trim_matches('"').replace("$HOME", &home().to_string_lossy());
                    return PathBuf::from(value);
                }
            }
        }
        home().join("Pictures")
    }
    #[cfg(not(target_os = "linux"))]
    {
        home().join("Pictures")
    }
}

/// `path` without Windows' `\\?\` prefix, which `canonicalize` adds there: the C runtime's `stat` (the engine library's
/// file checks) refuses such paths. Kept when the path needs it (longer than MAX_PATH).
pub fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if text.len() < 260 => match rest.strip_prefix(r"UNC\") {
            Some(share) => PathBuf::from(format!(r"\\{share}")),
            None if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
            None => path.to_path_buf(),
        },
        _ => path.to_path_buf(),
    }
}

/// Bundled resources: the engine library, guest tools, firmwarekit and its helpers.
///
/// Looked up, in order: `PRISMOCEAN_RESOURCES`; `resources/` next to the executable (dev builds); `../Resources`
/// (macOS app bundle); `../lib/prismocean` (Linux AppImage / install prefix); the executable's own payload, unpacked
/// (the Windows single-file build, [`crate::bundle`]; unpacked here, without progress, when the app hasn't already).
#[derive(Debug, Clone)]
pub struct Resources {
    pub dir: PathBuf,
}

impl Resources {
    pub fn locate() -> Self {
        if let Some(dir) = std::env::var_os("PRISMOCEAN_RESOURCES") {
            return Self { dir: PathBuf::from(dir) };
        }
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.canonicalize().ok())
            .map(|p| plain(&p))
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let candidates = [exe_dir.join("resources"), exe_dir.join("../Resources"), exe_dir.join("../lib/prismocean")];
        if let Some(dir) = candidates.iter().find(|dir| dir.join(engine_file_name()).is_file()) {
            return Self { dir: dir.clone() };
        }
        if let Some(embedded) = crate::bundle::Embedded::current() {
            match embedded.unpack(&mut |_, _| {}) {
                Ok(dir) => return Self { dir },
                Err(e) => eprintln!("PrismOcean couldn't unpack its resources: {e}"),
            }
        }
        let dir = candidates.iter().find(|dir| dir.is_dir()).cloned().unwrap_or_else(|| exe_dir.join("resources"));
        Self { dir }
    }

    /// The executable's resource payload, when [`Resources::locate`] would have to unpack it first (a single-file
    /// build's first start of this version), so the app can show that happening.
    pub fn pending_unpack() -> Option<crate::bundle::Embedded> {
        if std::env::var_os("PRISMOCEAN_RESOURCES").is_some() {
            return None;
        }
        let exe_dir = std::env::current_exe().ok()?.canonicalize().ok().map(|p| plain(&p))?.parent()?.to_path_buf();
        if ["resources", "../Resources", "../lib/prismocean"]
            .iter()
            .any(|d| exe_dir.join(d).join(engine_file_name()).is_file())
        {
            return None;
        }
        crate::bundle::Embedded::current().filter(|e| !e.ready())
    }

    /// The engine library. `PRISMOCEAN_ENGINE` overrides it.
    pub fn engine(&self) -> PathBuf {
        std::env::var_os("PRISMOCEAN_ENGINE").map(PathBuf::from).unwrap_or_else(|| self.dir.join(engine_file_name()))
    }

    /// `armv6.itpack` / `armv7.itpack` and the preparer's guest helpers.
    pub fn guest_tools(&self) -> PathBuf {
        std::env::var_os("PRISMOCEAN_GUEST_TOOLS").map(PathBuf::from).unwrap_or_else(|| self.dir.join("guest-tools"))
    }

    pub fn firmwarekit(&self) -> PathBuf {
        std::env::var_os("PRISMOCEAN_FIRMWAREKIT")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.dir.join(exe_name("firmwarekit")))
    }

    pub fn usbmuxd(&self) -> PathBuf {
        std::env::var_os("PRISMOCEAN_USBMUXD")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.dir.join(if cfg!(windows) { "prismocean-usbmuxd.exe" } else { "usbmuxd-qemu" }))
    }

    /// The open source notices, one folder per bundled component (`prismocean_model::notices`).
    pub fn licenses(&self) -> PathBuf {
        self.dir.join("licenses")
    }
}

pub fn engine_file_name() -> &'static str {
    if cfg!(windows) {
        "libqemu-arm.dll"
    } else if cfg!(target_os = "macos") {
        "libqemu-arm.dylib"
    } else {
        "libqemu-arm.so"
    }
}

pub fn exe_name(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

/// This program, for starting worker processes. On Linux `/proc/self/exe` keeps working after the file on disk
/// is replaced (an update, or a rebuild while running).
pub fn worker_exe() -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    if Path::new("/proc/self/exe").exists() {
        return Ok(PathBuf::from("/proc/self/exe"));
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

#[cfg(test)]
mod plain_tests {
    use super::plain;
    use std::path::{Path, PathBuf};

    #[test]
    fn drops_the_verbatim_prefix() {
        assert_eq!(
            plain(Path::new(r"\\?\C:\lt\PrismOcean\prismocean.exe")),
            PathBuf::from(r"C:\lt\PrismOcean\prismocean.exe")
        );
        assert_eq!(plain(Path::new(r"\\?\UNC\host\Data\x")), PathBuf::from(r"\\host\Data\x"));
        assert_eq!(plain(Path::new(r"\\?\Volume{1234}\x")), PathBuf::from(r"\\?\Volume{1234}\x"));
        assert_eq!(plain(Path::new("/opt/prismocean")), PathBuf::from("/opt/prismocean"));
    }
}
