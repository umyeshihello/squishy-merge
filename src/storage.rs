//! Small text files in the app's private directory.

use std::fs;
use std::io;
use std::path::PathBuf;

use macroquad::logging::warn;

use crate::platform;

#[derive(Clone, Copy)]
pub enum File {
    Profile,
    SavedRun,
}

impl File {
    fn path(self) -> io::Result<PathBuf> {
        let name = match self {
            File::Profile => "profile.txt",
            File::SavedRun => "run.txt",
        };
        let dir = platform::data_dir().ok_or_else(|| io::Error::other("no data directory"))?;
        Ok(dir.join(name))
    }
}

pub fn read(file: File) -> Option<String> {
    fs::read_to_string(file.path().ok()?).ok()
}

/// Write to a temporary file first, so a crash never leaves half a file behind.
pub fn write(file: File, text: &str) {
    let result = file.path().and_then(|path| {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, text)?;
        fs::rename(&temporary, &path)
    });
    if let Err(error) = result {
        warn!("could not save: {}", error);
    }
}

pub fn delete(file: File) {
    if let Ok(path) = file.path() {
        // The file is often missing already, which is fine.
        let _ = fs::remove_file(path);
    }
}
