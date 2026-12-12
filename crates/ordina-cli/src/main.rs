use ordina_core::Kernel;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

const USAGE: &str =
    "usage: ordina run SEED TICKS [--save PATH] | ordina resume PATH TICKS [--save PATH]";

fn atomic_save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing file name"))?;
    for attempt in 0..100 {
        let temp = parent.join(format!(
            ".{}.{}.{}.tmp",
            name.to_string_lossy(),
            std::process::id(),
            attempt
        ));
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = result.and_then(|()| fs::rename(&temp, path));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        return result;
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "unable to create temporary save",
    ))
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("{USAGE}");
        return Ok(());
    }
    let (mut kernel, ticks) = match args.as_slice() {
        [command, input, ticks, ..] if command == "run" => {
            (Kernel::new(input.parse()?), ticks.parse::<u64>()?)
        }
        [command, input, ticks, ..] if command == "resume" => {
            (Kernel::restore(&fs::read(input)?)?, ticks.parse::<u64>()?)
        }
        _ => return Err(USAGE.into()),
    };
    let save = match &args[3..] {
        [] => None,
        [flag, path] if flag == "--save" => Some(Path::new(path)),
        _ => return Err(USAGE.into()),
    };
    kernel.advance(ticks)?;
    if let Some(path) = save {
        atomic_save(path, &kernel.snapshot())?;
    }
    let sample = kernel
        .last_sample()
        .map_or_else(|| "none".to_owned(), |s| format!("{:016x}", s.value));
    println!(
        "seed={} tick={} sample={sample}",
        kernel.seed(),
        kernel.tick()
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ordina: {e}");
        std::process::exit(1);
    }
}
