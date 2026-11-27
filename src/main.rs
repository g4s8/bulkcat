use std::{
    fs,
    io::{self, Read, Write},
    path::{self, PathBuf},
    process::ExitCode,
};

use clap::Parser;
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("cannot read metadata for path {path:?}: {source}")]
    ReadMetadata {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("--dir must point to a directory: {0:?}")]
    NotDirectory(PathBuf),

    #[error("walk: {0}")]
    Walk(#[from] walkdir::Error),

    #[error("open file {path:?}: {source}")]
    Open {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("read file {path:?}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("print file {path:?}: {source}")]
    Print {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("write to stdout: {0}")]
    Stdout(#[source] io::Error),

    #[error("invalid glob: {0}")]
    Glob(#[from] globset::Error),
}

#[derive(Parser)]
struct Args {
    /// Glob matched against paths relative to --dir.
    #[arg(value_name = "GLOB", default_value = "**")]
    pattern: String,

    #[arg(long, default_value = ".")]
    dir: PathBuf,

    #[arg(long, default_value_t = 0)]
    depth: usize,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(io::stderr().lock(), "error: {err}");
            ExitCode::from(1)
        }
    }
}

fn run(args: Args) -> Result<(), AppError> {
    let pattern = args.pattern.trim_start_matches("./");
    let matcher = globset::GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()?
        .compile_matcher();

    let max_depth = if args.depth == 0 {
        usize::MAX
    } else {
        args.depth
    };

    let metadata = fs::symlink_metadata(&args.dir).map_err(|source| AppError::ReadMetadata {
        path: args.dir.clone(),
        source,
    })?;
    if !metadata.is_dir() {
        return Err(AppError::NotDirectory(args.dir));
    }

    let mut out = io::stdout().lock();

    for entry in walkdir::WalkDir::new(&args.dir)
        .max_depth(max_depth)
        .follow_root_links(false)
    {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }

        let relative = entry
            .path()
            .strip_prefix(&args.dir)
            .expect("walkdir entry is under --dir");

        if !matcher.is_match(relative) {
            continue;
        }

        write_file(entry.path(), &mut out)?;
    }

    out.flush().map_err(AppError::Stdout)?;

    Ok(())
}

fn write_file(path: &path::Path, out: &mut impl Write) -> Result<(), AppError> {
    let mut file = fs::File::open(path).map_err(|source| AppError::Open {
        path: path.to_path_buf(),
        source,
    })?;

    let Some(prefix) = text_prefix(&mut file).map_err(|source| AppError::Read {
        path: path.to_path_buf(),
        source,
    })?
    else {
        writeln!(out, "# {} (binary)", path.display()).map_err(AppError::Stdout)?;
        return Ok(());
    };

    writeln!(out, "# {}", path.display()).map_err(AppError::Stdout)?;
    out.write_all(&prefix).map_err(AppError::Stdout)?;

    io::copy(&mut file, out).map_err(|source| AppError::Print {
        path: path.to_path_buf(),
        source,
    })?;

    writeln!(out).map_err(AppError::Stdout)?;

    file.flush().map_err(AppError::Stdout)?;

    Ok(())
}

fn text_prefix(file: &mut impl io::Read) -> io::Result<Option<Vec<u8>>> {
    const SAMPLE_SIZE: u64 = 1024;

    let mut prefix = Vec::with_capacity(SAMPLE_SIZE as usize);
    file.take(SAMPLE_SIZE).read_to_end(&mut prefix)?;
    Ok(content_inspector::inspect(&prefix)
        .is_text()
        .then_some(prefix))
}
