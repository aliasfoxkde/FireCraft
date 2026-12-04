//! The full `.fw.png` read/write path plus the desktop
//! [`engine::platform::FileSystem`] implementation.
//!
//! The pure byte-processing half lives in the wasm-clean [`io`] crate
//! (`io::fireworks`) so the editor's non-native `open`/`save` and the
//! CLI run the same code; this module re-exports it with the CLI's own
//! [`CliError`] wrapper and adds the desktop filesystem.

use crate::CliError;

pub use io::fireworks::Loaded;

/// Wraps [`io::fireworks::open`] in the CLI's error type.
pub fn open(bytes: &[u8]) -> Result<Loaded, CliError> {
    io::fireworks::open(bytes).map_err(|error| CliError(error.0))
}

/// Wraps [`io::fireworks::save`] in the CLI's error type.
pub fn save(
    document: &doc::Document,
    unknown: &doc::fwmap::UnknownBag,
    original: &[fwpng::chunk::RawChunk],
) -> Result<Vec<u8>, CliError> {
    io::fireworks::save(document, unknown, original).map_err(|error| CliError(error.0))
}

/// The desktop file system, injected into engine services. Lives here
/// (not in `engine`) so the engine crate stays wasm-clean by
/// construction.
pub struct StdFs;

impl engine::platform::FileSystem for StdFs {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, engine::EngineError> {
        std::fs::read(path).map_err(|error| engine::EngineError::Io {
            path: path.to_owned(),
            detail: error.to_string(),
        })
    }

    fn write_file(&self, path: &str, bytes: &[u8]) -> Result<(), engine::EngineError> {
        std::fs::write(path, bytes).map_err(|error| engine::EngineError::Io {
            path: path.to_owned(),
            detail: error.to_string(),
        })
    }

    fn exists(&self, path: &str) -> bool {
        std::path::Path::new(path).exists()
    }

    fn read_dir(&self, path: &str) -> Result<Vec<String>, engine::EngineError> {
        let mut names = Vec::new();
        let entries = std::fs::read_dir(path).map_err(|error| engine::EngineError::Io {
            path: path.to_owned(),
            detail: error.to_string(),
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| engine::EngineError::Io {
                path: path.to_owned(),
                detail: error.to_string(),
            })?;
            if entry
                .file_type()
                .map_err(|error| engine::EngineError::Io {
                    path: path.to_owned(),
                    detail: error.to_string(),
                })?
                .is_file()
            {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    fn remove_file(&self, path: &str) -> Result<(), engine::EngineError> {
        std::fs::remove_file(path).map_err(|error| engine::EngineError::Io {
            path: path.to_owned(),
            detail: error.to_string(),
        })
    }
}
