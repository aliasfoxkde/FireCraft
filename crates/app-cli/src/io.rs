//! The full `.fw.png` read/write path plus the desktop
//! [`engine::platform::FileSystem`] implementation.
//!
//! Open: PNG chunks → `mkTS` node tree → typed document + unknown bag,
//! with the file's `mkBT` tiles joined into the document's raster bank
//! (`TIDi` → tile, ARGB converted). Save: document + bag → canonical
//! tree → zlib → `mkTS` re-embedded into the original chunk stream
//! (everything else rides along verbatim — `prVW`, the legacy `mkBS`
//! copy — the same preservation posture as the model's unknown bag);
//! bank tiles the original stream does not carry (minted at runtime)
//! are appended before `IEND`.

use doc::{Document, fwmap};
use fwpng::chunk::{PNG_SIGNATURE, RawChunk, parse_chunks, write_chunk};
use fwpng::document::parse_mkts;
use fwpng::nodetree;
use std::collections::BTreeSet;
use std::io::Write as _;

use crate::CliError;

/// One opened document and everything needed to write it back.
pub struct Loaded {
    /// The typed document.
    pub document: Document,
    /// Nodes the model does not interpret, preserved for re-emit.
    pub unknown: doc::fwmap::UnknownBag,
    /// The original file's chunk stream (mkTS is replaced on save).
    pub chunks: Vec<RawChunk>,
}

/// Joins a file's `mkBT` tiles into `document`'s raster bank (`TIDi`
/// → tile, ARGB → RGBA8). A 256×256 grayscale tile has no 128×128
/// RGBA bank slot — skipped here; a `TILv` that references one fails
/// loudly at render ([`compose::ComposeError::TileBankMiss`]) rather
/// than at load, so unreferenced strays stay harmless.
fn join_tiles(document: &mut Document, chunks: &[RawChunk]) -> Result<(), CliError> {
    if !chunks.iter().any(|chunk| &chunk.ctype == b"mkBT") {
        return Ok(());
    }
    let images =
        fwpng::parse_mkbt_chunks(chunks).map_err(|error| CliError(format!("mkBT: {error}")))?;
    for image in images {
        if image.grayscale {
            continue;
        }
        let plane: [u8; raster::TILE_BYTES] = image
            .to_rgba8()
            .try_into()
            .map_err(|_| CliError(format!("mkBT tile {} is not 128×128", image.index)))?;
        document
            .tiles
            .insert(image.index, raster::Tile::from_rgba8(plane));
    }
    Ok(())
}

/// Parses a `.fw.png` byte stream into its document.
pub fn open(bytes: &[u8]) -> Result<Loaded, CliError> {
    let chunks = parse_chunks(bytes).map_err(|error| CliError(format!("parse: {error}")))?;
    let Some(nodes) = parse_mkts(&chunks).map_err(|error| CliError(format!("mkTS: {error}")))?
    else {
        return Err(CliError(
            "no mkTS node tree in file (not a Fireworks document?)".to_owned(),
        ));
    };
    let (mut document, unknown) =
        fwmap::read(&nodes).map_err(|error| CliError(format!("model: {error}")))?;
    join_tiles(&mut document, &chunks)?;
    Ok(Loaded {
        document,
        unknown,
        chunks,
    })
}

/// Re-emits `document` canonically into the chunk stream of
/// `original`, producing a full `.fw.png` file's bytes.
pub fn save(
    document: &Document,
    unknown: &doc::fwmap::UnknownBag,
    original: &[RawChunk],
) -> Result<Vec<u8>, CliError> {
    let (tree, _stats) =
        fwmap::write(document, unknown).map_err(|error| CliError(format!("write: {error}")))?;
    let inflated = nodetree::serialize(&tree);
    let mut compressed = Vec::new();
    let mut encoder =
        flate2::write::ZlibEncoder::new(&mut compressed, flate2::Compression::default());
    encoder
        .write_all(&inflated)
        .map_err(|error| CliError(format!("deflate: {error}")))?;
    encoder
        .finish()
        .map_err(|error| CliError(format!("deflate: {error}")))?;

    let mut out = Vec::from(PNG_SIGNATURE);
    // A never-opened document has no original stream: mint a fresh one
    // around the new tree (IHDR sized from the canvas, RGBA8). The
    // refusal below stays for real files that lost their mkTS — those
    // are suspicious, a blank slate is not.
    if original.is_empty() {
        let canvas = &document.info.canvas;
        let width = u32::try_from(canvas.width.max(1.0) as u64).unwrap_or(u32::MAX);
        let height = u32::try_from(canvas.height.max(1.0) as u64).unwrap_or(u32::MAX);
        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&width.to_be_bytes());
        ihdr.extend_from_slice(&height.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        write_chunk(&mut out, b"IHDR", &ihdr);
        write_chunk(&mut out, b"mkTS", &compressed);
        // Every bank tile the document owns: without them the file
        // names a tile the bank does not carry, and every render of it
        // fails with a tile-bank miss.
        let every: BTreeSet<u32> = document.tiles.ids().collect();
        write_new_tiles(&mut out, document, &every)?;
        write_chunk(&mut out, b"IEND", &[]);
        return Ok(out);
    }
    // The bank tiles whose file copy is missing or stale — the ones a
    // save must serialize. The rest ride along verbatim (byte-exact
    // round-trips of an untouched file), and a tile the bank edited
    // is re-encoded so the edit survives the round trip. A malformed
    // tile stream refuses: the id set cannot be known, so neither a
    // verbatim nor a merged re-emit is honest.
    let _original_ids = original_tile_ids(original)?;
    let stale = stale_tiles(document, original);
    let mut tree_written = false;
    let mut index = 0usize;
    while index < original.len() {
        let chunk = &original[index];
        if &chunk.ctype == b"mkBT" {
            // Copy the whole stream verbatim, or drop it: a stale
            // tile is re-encoded before IEND instead.
            let mut end = index + 1;
            while end < original.len()
                && &original[end].ctype == b"mkBT"
                && original[end].data.len() >= 4
                && original[end].data[..4] != fwpng::MKBT_MAGIC
            {
                end += 1;
            }
            let stream = &original[index..end];
            let id = stream_index(&stream.iter().collect::<Vec<_>>());
            if !id.is_some_and(|id| stale.contains(&id)) {
                for part in stream {
                    write_chunk(&mut out, b"mkBT", &part.data);
                }
            }
            index = end;
            continue;
        }
        if &chunk.ctype == b"IEND" {
            write_new_tiles(&mut out, document, &stale)?;
        }
        if &chunk.ctype == b"mkTS" {
            if tree_written {
                index += 1;
                continue; // one canonical tree, not the split originals
            }
            write_chunk(&mut out, b"mkTS", &compressed);
            tree_written = true;
        } else {
            write_chunk(&mut out, &chunk.ctype, &chunk.data);
        }
        index += 1;
    }
    if !tree_written {
        return Err(CliError(
            "original stream has no mkTS chunk; refusing to invent one".to_owned(),
        ));
    }
    Ok(out)
}

/// The tile ids one original chunk stream carries. A malformed tile
/// stream refuses — the id set cannot be known, so neither a verbatim
/// nor a merged re-emit is honest.
fn original_tile_ids(original: &[RawChunk]) -> Result<BTreeSet<u32>, CliError> {
    if !original.iter().any(|chunk| &chunk.ctype == b"mkBT") {
        return Ok(BTreeSet::new());
    }
    Ok(fwpng::parse_mkbt_chunks(original)
        .map_err(|error| CliError(format!("mkBT: {error}")))?
        .into_iter()
        .map(|tile| tile.index)
        .collect())
}

/// The original stream's `mkBT` chunks grouped into tile streams: a
/// payload that starts with the tile magic begins a stream, and every
/// following `mkBT` chunk continues it (a high-entropy tile's
/// compressed stream exceeds one chunk).
fn tile_streams(original: &[RawChunk]) -> Vec<Vec<&RawChunk>> {
    let mut streams: Vec<Vec<&RawChunk>> = Vec::new();
    for chunk in original {
        if &chunk.ctype != b"mkBT" {
            continue;
        }
        let starts_stream = chunk.data.len() >= 4 && chunk.data[..4] == fwpng::MKBT_MAGIC;
        if starts_stream {
            streams.push(Vec::new());
        }
        match streams.last_mut() {
            Some(stream) => stream.push(chunk),
            // A continuation with no stream to continue: the reader
            // refuses such a file outright, so the writer keeps the
            // chunk in its own group rather than guessing.
            None => streams.push(vec![chunk]),
        }
    }
    streams
}

/// The tile id one original tile stream carries, read from its header.
fn stream_index(stream: &[&RawChunk]) -> Option<u32> {
    let head = stream.first()?;
    let bytes = head.data.get(4..8)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], 0]) >> 8)
}

/// The bank ids whose file copy is missing or no longer matches the
/// bank — the tiles a save must re-encode. An id the file carries
/// unchanged rides along verbatim, so an untouched file stays
/// byte-identical; an id the bank edited is re-encoded, so a painted
/// pixel survives the round trip.
fn stale_tiles(document: &Document, original: &[RawChunk]) -> BTreeSet<u32> {
    let mut stale = BTreeSet::new();
    let streams = tile_streams(original);
    for id in document.tiles.ids() {
        let Some(tile) = document.tiles.get(id) else {
            continue;
        };
        let file_copy = streams.iter().find_map(|stream| {
            if stream_index(stream) != Some(id) {
                return None;
            }
            let payloads: Vec<&[u8]> = stream.iter().map(|chunk| chunk.data.as_slice()).collect();
            fwpng::parse_mkbt_stream(&payloads)
                .ok()
                .filter(|image| !image.grayscale)
                .map(|image| image.to_rgba8())
        });
        match file_copy {
            Some(pixels) if pixels == tile.pixels() => {}
            _ => {
                stale.insert(id);
            }
        }
    }
    stale
}

/// Serializes the document bank's `fresh` tile ids into `mkBT` chunks
/// (bank order, lowest id first). A high-entropy tile's compressed
/// stream exceeds one 64 KiB chunk; [`fwpng::encode_mkbt`] splits it
/// into the header-carrying first payload plus raw continuations.
fn write_new_tiles(
    out: &mut Vec<u8>,
    document: &Document,
    fresh: &BTreeSet<u32>,
) -> Result<(), CliError> {
    for id in fresh {
        let Some(tile) = document.tiles.get(*id) else {
            continue;
        };
        for payload in fwpng::encode_mkbt(*id, tile.pixels())
            .map_err(|error| CliError(format!("mkBT encode: {error}")))?
        {
            write_chunk(out, b"mkBT", &payload);
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

    use super::*;

    fn document() -> Document {
        let mut document = Document::default();
        document.info.canvas.width = 64.0;
        document.info.canvas.height = 64.0;
        document
    }

    fn chunk(ctype: &[u8; 4], data: &[u8]) -> RawChunk {
        RawChunk {
            ctype: *ctype,
            data: data.to_vec(),
            offset: 0,
            crc: 0,
        }
    }

    fn tile_chunks(id: u32, pixels: &[u8]) -> Vec<RawChunk> {
        fwpng::encode_mkbt(id, pixels)
            .unwrap()
            .into_iter()
            .map(|payload| chunk(b"mkBT", &payload))
            .collect()
    }

    #[test]
    fn new_file_save_and_open_preserve_canvas_and_emit_required_png_chunks() {
        let document = document();
        let bytes = save(&document, &fwmap::UnknownBag::default(), &[]).unwrap();
        assert!(bytes.starts_with(&PNG_SIGNATURE));
        let chunks = parse_chunks(&bytes).unwrap();
        assert_eq!(chunks.first().unwrap().ctype, *b"IHDR");
        assert!(chunks.iter().any(|part| part.ctype == *b"mkTS"));
        assert_eq!(chunks.last().unwrap().ctype, *b"IEND");

        let loaded = open(&bytes).unwrap();
        assert_eq!(loaded.document.info.canvas.width, 64.0);
        assert_eq!(loaded.document.info.canvas.height, 64.0);
        assert!(loaded.unknown.iter().next().is_none());
    }

    #[test]
    fn open_and_save_report_malformed_or_missing_document_trees() {
        let malformed = open(b"not png").err().unwrap().to_string();
        assert!(malformed.contains("parse:"));

        let mut png = Vec::from(PNG_SIGNATURE);
        write_chunk(&mut png, b"IEND", &[]);
        assert!(
            open(&png)
                .err()
                .unwrap()
                .to_string()
                .contains("no mkTS node tree")
        );

        let original = [chunk(b"IEND", &[])];
        assert!(
            save(&document(), &fwmap::UnknownBag::default(), &original)
                .err()
                .unwrap()
                .to_string()
                .contains("no mkTS chunk")
        );
    }

    #[test]
    fn tile_stream_helpers_group_continuations_and_decode_tile_ids() {
        let first = chunk(b"mkBT", &[0xFA, 0xCE, 0xCA, 0xFE, 1, 2, 3, 4]);
        let second = chunk(b"mkBT", &[5, 6, 7, 8]);
        let non_tile = chunk(b"tEXt", b"metadata");
        let mut tile_start = Vec::from(fwpng::MKBT_MAGIC);
        tile_start.extend_from_slice(&[0, 0, 9, 0]);
        let start = chunk(b"mkBT", &tile_start);
        let continuation = chunk(b"mkBT", &[10, 11]);
        let next_start = chunk(b"mkBT", &tile_start);

        assert_eq!(stream_index(&[]), None);
        assert_eq!(stream_index(&[&first]), Some(0x010203));
        let payloads = [
            first.clone(),
            non_tile,
            start.clone(),
            continuation.clone(),
            next_start.clone(),
            second,
        ];
        let streams = tile_streams(&payloads);
        assert_eq!(streams.len(), 3);
        assert_eq!(streams[0].len(), 1);
        assert_eq!(streams[1].len(), 2);
        assert_eq!(streams[2].len(), 2);
        assert_eq!(stream_index(&streams[1]), Some(9));
    }

    #[test]
    fn tile_bank_join_and_new_file_save_round_trip_pixel_bytes() {
        let pixels = [0_u8; raster::TILE_BYTES];
        let tiles = tile_chunks(7, &pixels);
        assert!(original_tile_ids(&[]).unwrap().is_empty());
        assert_eq!(original_tile_ids(&tiles).unwrap(), BTreeSet::from([7]));

        let mut doc = document();
        join_tiles(&mut doc, &tiles).unwrap();
        assert_eq!(doc.tiles.get(7).unwrap().pixels().as_slice(), pixels);

        let mut with_tile = document();
        with_tile.tiles.insert(7, raster::Tile::from_rgba8(pixels));
        let bytes = save(&with_tile, &fwmap::UnknownBag::default(), &[]).unwrap();
        let reopened = open(&bytes).unwrap();
        assert_eq!(reopened.document.tiles.ids().collect::<Vec<_>>(), [7]);
        assert_eq!(
            reopened.document.tiles.get(7).unwrap().pixels().as_slice(),
            pixels
        );

        let malformed = [chunk(b"mkBT", b"not a tile")];
        assert!(original_tile_ids(&malformed).is_err());
        assert!(join_tiles(&mut document(), &malformed).is_err());
    }

    #[test]
    fn stale_tile_detection_keeps_identical_payloads_and_marks_edits_for_rewrite() {
        let pixels = [0_u8; raster::TILE_BYTES];
        let tile_payloads = tile_chunks(11, &pixels);
        let mut original = Vec::new();
        original.extend(tile_payloads.iter().cloned());

        let mut unchanged = document();
        unchanged.tiles.insert(11, raster::Tile::from_rgba8(pixels));
        assert!(stale_tiles(&unchanged, &original).is_empty());

        let mut changed = [0_u8; raster::TILE_BYTES];
        changed[0] = 255;
        unchanged
            .tiles
            .insert(11, raster::Tile::from_rgba8(changed));
        assert_eq!(stale_tiles(&unchanged, &original), BTreeSet::from([11]));
        assert_eq!(stale_tiles(&document(), &original), BTreeSet::new());
    }
}
