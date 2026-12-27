//! Small text files in the app's private directory.
//!
//! Flash storage sometimes takes its time, so a background thread does the writing and the
//! game never waits for it. Jobs run in order.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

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

enum Job {
    Write(File, String),
    Delete(File),
    /// Answer once all earlier jobs are done.
    Report(Sender<()>),
}

/// Read a file, including anything that was still waiting to be written.
pub fn read(file: File) -> Option<String> {
    let (sender, done) = channel();
    submit(Job::Report(sender));
    // Fails only when the background thread is gone, and then nothing is waiting.
    let _ = done.recv();
    fs::read_to_string(file.path().ok()?).ok()
}

pub fn write(file: File, text: String) {
    submit(Job::Write(file, text));
}

pub fn delete(file: File) {
    submit(Job::Delete(file));
}

fn submit(job: Job) {
    static WORKER: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let (sender, jobs) = channel();
        thread::spawn(move || work(jobs));
        Mutex::new(sender)
    });
    if worker.lock().unwrap_or_else(PoisonError::into_inner).send(job).is_err() {
        warn!("could not save: the storage thread has stopped");
    }
}

fn work(jobs: Receiver<Job>) {
    for job in jobs {
        let result = match job {
            Job::Write(file, text) => file.path().and_then(|path| replace(&path, &text)),
            Job::Delete(file) => file.path().and_then(|path| remove(&path)),
            Job::Report(sender) => {
                // Nobody listening any more is fine.
                let _ = sender.send(());
                Ok(())
            }
        };
        if let Err(error) = result {
            warn!("could not save: {}", error);
        }
    }
}

/// Write to a temporary file first, so a crash never leaves half a file behind.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
