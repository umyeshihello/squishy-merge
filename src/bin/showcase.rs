//! Renders footage of the game as PNG frames. Usage: `showcase <scene> <directory>`

use std::path::PathBuf;
use std::process::ExitCode;

use squishy_merge::showcase::{self, Scene};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let scene = args.next().and_then(|name| Scene::from_name(&name));
    let (Some(scene), Some(directory)) = (scene, args.next()) else {
        eprintln!("usage: showcase <{}> <directory>", Scene::ALL.map(Scene::name).join("|"));
        return ExitCode::FAILURE;
    };
    showcase::render(scene, PathBuf::from(directory));
    ExitCode::SUCCESS
}
