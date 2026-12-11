use serde::{Deserialize, Serialize};

/// Copy-on-write pixel buffer backed by `Arc<Vec<u8>>`.
///
/// Cloning (such as during `Document::snapshot` for undo/redo) is an O(1)
/// atomic reference-count increment; mutation via `DerefMut` calls
/// `Arc::make_mut` so untouched bitmaps share storage across snapshots.
#[derive(Clone, Debug, Eq, Default)]
pub struct CowPixels(std::sync::Arc<Vec<u8>>);

impl PartialEq for CowPixels {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

impl PartialEq<Vec<u8>> for CowPixels {
    fn eq(&self, other: &Vec<u8>) -> bool {
        *self.0 == *other
    }
}

impl From<Vec<u8>> for CowPixels {
    fn from(v: Vec<u8>) -> Self {
        Self(std::sync::Arc::new(v))
    }
}

impl std::ops::Deref for CowPixels {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for CowPixels {
    fn deref_mut(&mut self) -> &mut Self::Target {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl Serialize for CowPixels {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = self.0.as_slice();
        if bytes.len() >= 1024 && bytes.len().is_multiple_of(4) {
            // Compact RGBA run-length encoding ("fc:rle1:<hex>"): compresses mostly-transparent
            // 1920x1080 Paint Layers from ~25 MB JSON arrays down to a few KB.
            let mut out = String::from("fc:rle1:");
            let mut i = 0usize;
            while i < bytes.len() {
                let px = [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
                let mut run = 1u32;
                while i + (run as usize) * 4 < bytes.len() && run < 65_535 {
                    let j = i + (run as usize) * 4;
                    if [bytes[j], bytes[j + 1], bytes[j + 2], bytes[j + 3]] == px {
                        run += 1;
                    } else {
                        break;
                    }
                }
                use std::fmt::Write;
                let _ = write!(
                    out,
                    "{:04x}{:02x}{:02x}{:02x}{:02x}",
                    run, px[0], px[1], px[2], px[3]
                );
                i += (run as usize) * 4;
            }
            return serializer.serialize_str(&out);
        }
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for CowPixels {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Encoded(String),
            Raw(Vec<u8>),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Raw(v) => Ok(Self(std::sync::Arc::new(v))),
            Repr::Encoded(s) => {
                let payload = s.strip_prefix("fc:rle1:").ok_or_else(|| {
                    serde::de::Error::custom("unsupported CowPixels encoding prefix")
                })?;
                if !payload.len().is_multiple_of(12) {
                    return Err(serde::de::Error::custom("malformed CowPixels RLE length"));
                }
                let mut out = Vec::new();
                let (chunks, _) = payload.as_bytes().as_chunks::<12>();
                for chunk in chunks {
                    let hex_str = std::str::from_utf8(chunk)
                        .map_err(|e| serde::de::Error::custom(format!("utf8: {e}")))?;
                    let run = u16::from_str_radix(&hex_str[0..4], 16)
                        .map_err(|e| serde::de::Error::custom(format!("run: {e}")))?;
                    let r = u8::from_str_radix(&hex_str[4..6], 16)
                        .map_err(|e| serde::de::Error::custom(format!("r: {e}")))?;
                    let g = u8::from_str_radix(&hex_str[6..8], 16)
                        .map_err(|e| serde::de::Error::custom(format!("g: {e}")))?;
                    let b = u8::from_str_radix(&hex_str[8..10], 16)
                        .map_err(|e| serde::de::Error::custom(format!("b: {e}")))?;
                    let a = u8::from_str_radix(&hex_str[10..12], 16)
                        .map_err(|e| serde::de::Error::custom(format!("a: {e}")))?;
                    for _ in 0..run {
                        out.extend_from_slice(&[r, g, b, a]);
                    }
                }
                Ok(Self(std::sync::Arc::new(out)))
            }
        }
    }
}

