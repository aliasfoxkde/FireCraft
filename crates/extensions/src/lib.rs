//! Shared, side-effect-free extension package metadata.
//!
//! This crate validates package identity and declared capabilities. It
//! does not load or execute extension code, grant permissions, or expose
//! document mutation. Those actions must be implemented through the
//! canonical engine session after the production app has converged on it.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Current extension manifest schema. Increment only with a documented
/// migration or an explicit incompatibility.
pub const MANIFEST_SCHEMA: u32 = 1;
/// Maximum encoded manifest size accepted by the parser.
pub const MAX_MANIFEST_BYTES: usize = 65_536;

/// A package's declared target environments.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    /// Native desktop application.
    Native,
    /// Browser-based WebAssembly application.
    Wasm,
}

/// A capability an extension may request from the host.
///
/// These declarations are descriptive only until a host-side dispatcher
/// checks explicit user grants for every operation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    /// Read non-sensitive active document metadata.
    DocumentReadSummary,
    /// Read visible object properties through approved host operations.
    DocumentReadVisible,
    /// Apply undoable edits through approved host operations.
    DocumentWriteActiveLayer,
    /// Use the active document's host-managed open service.
    FilesOpen,
    /// Use the active document's host-managed save service.
    FilesSave,
    /// Make network requests to separately approved origins.
    NetworkRequest,
    /// Read or write the system clipboard through the host.
    Clipboard,
    /// Read redacted diagnostics for the active session.
    DiagnosticsRead,
}

/// Validated, versioned metadata for one extension package.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Manifest schema version.
    pub schema: u32,
    /// Reverse-domain package identifier, for example `org.example.palette`.
    pub id: String,
    /// Semver package version.
    pub version: String,
    /// Minimum compatible extension API major version.
    pub api_major: u32,
    /// Human-readable package name.
    pub name: String,
    /// Publisher or author name.
    pub author: String,
    /// Human-readable purpose.
    pub description: String,
    /// Whether the package is part of the `FireCraft` distribution.
    pub bundled: bool,
    /// Whether the package is enabled on first install. Must be false.
    pub default_enabled: bool,
    /// Supported host targets.
    pub targets: Vec<Target>,
    /// Capabilities requested by this package.
    pub capabilities: Vec<Capability>,
}

/// Manifest validation failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestError {
    /// The schema version is not supported.
    UnsupportedSchema(u32),
    /// One required field is empty or invalid.
    InvalidField(&'static str),
    /// Package asked to turn itself on by default.
    EnabledByDefault,
    /// Duplicate target or capability entry.
    DuplicateDeclaration(&'static str),
    /// There are too many declared capabilities or targets.
    TooManyDeclarations(&'static str),
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported extension manifest schema {version}")
            }
            Self::InvalidField(field) => {
                write!(formatter, "invalid extension manifest field {field}")
            }
            Self::EnabledByDefault => formatter.write_str("extensions must be disabled by default"),
            Self::DuplicateDeclaration(field) => write!(formatter, "duplicate extension {field}"),
            Self::TooManyDeclarations(field) => write!(formatter, "too many extension {field}"),
        }
    }
}

impl std::error::Error for ManifestError {}

impl Manifest {
    /// Parses JSON and validates its contents. Unknown JSON fields are rejected.
    pub fn parse_json(source: &str) -> Result<Self, ManifestParseError> {
        if source.len() > MAX_MANIFEST_BYTES {
            return Err(ManifestParseError::TooLarge);
        }
        let manifest: Self = serde_json::from_str(source).map_err(ManifestParseError::Json)?;
        manifest.validate().map_err(ManifestParseError::Invalid)?;
        Ok(manifest)
    }

    /// Validates bounded user-facing metadata and declarations.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.schema != MANIFEST_SCHEMA {
            return Err(ManifestError::UnsupportedSchema(self.schema));
        }
        if !valid_id(&self.id) {
            return Err(ManifestError::InvalidField("id"));
        }
        for (field, value, limit) in [
            ("version", self.version.as_str(), 64),
            ("name", self.name.as_str(), 120),
            ("author", self.author.as_str(), 120),
            ("description", self.description.as_str(), 1000),
        ] {
            if value.trim().is_empty() || value.len() > limit || value.chars().any(char::is_control)
            {
                return Err(ManifestError::InvalidField(field));
            }
            if field == "version" && !valid_semver(value) {
                return Err(ManifestError::InvalidField("version"));
            }
        }
        if self.api_major == 0 {
            return Err(ManifestError::InvalidField("api_major"));
        }
        if self.default_enabled {
            return Err(ManifestError::EnabledByDefault);
        }
        validate_unique("targets", self.targets.iter().copied(), 2)?;
        validate_unique("capabilities", self.capabilities.iter().copied(), 16)?;
        if self.targets.is_empty() {
            return Err(ManifestError::InvalidField("targets"));
        }
        Ok(())
    }
}

/// JSON syntax or manifest validation error.
#[derive(Debug)]
pub enum ManifestParseError {
    /// Encoded input exceeded the parser's hard size limit.
    TooLarge,
    /// JSON was malformed or contained an unknown field/value.
    Json(serde_json::Error),
    /// Parsed manifest did not satisfy the schema rules.
    Invalid(ManifestError),
}

impl std::fmt::Display for ManifestParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => formatter.write_str("extension manifest exceeds the size limit"),
            Self::Json(error) => write!(formatter, "invalid extension manifest JSON: {error}"),
            Self::Invalid(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ManifestParseError {}

fn valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    (2..=8).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && part.as_bytes()[0].is_ascii_lowercase()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && part.as_bytes()[part.len() - 1].is_ascii_alphanumeric()
        })
        && id.len() <= 255
}

fn valid_semver(version: &str) -> bool {
    let (version, build) = version
        .split_once('+')
        .map_or((version, None), |(base, build)| (base, Some(build)));
    if build.is_some_and(|value| !valid_identifiers(value, false)) {
        return false;
    }
    let (core, prerelease) = version
        .split_once('-')
        .map_or((version, None), |(core, suffix)| (core, Some(suffix)));
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3
        && numbers.iter().all(|number| {
            !number.is_empty()
                && number.bytes().all(|byte| byte.is_ascii_digit())
                && (*number == "0" || !number.starts_with('0'))
        })
        && prerelease.is_none_or(|suffix| valid_identifiers(suffix, true))
}

fn valid_identifiers(value: &str, reject_numeric_leading_zero: bool) -> bool {
    value.split('.').all(|identifier| {
        !identifier.is_empty()
            && identifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && (!reject_numeric_leading_zero
                || !identifier.bytes().all(|byte| byte.is_ascii_digit())
                || identifier == "0"
                || !identifier.starts_with('0'))
    })
}

fn validate_unique<T: Copy + Ord>(
    field: &'static str,
    values: impl Iterator<Item = T>,
    limit: usize,
) -> Result<(), ManifestError> {
    let values: Vec<T> = values.collect();
    if values.len() > limit {
        return Err(ManifestError::TooManyDeclarations(field));
    }
    if values.iter().copied().collect::<BTreeSet<_>>().len() != values.len() {
        return Err(ManifestError::DuplicateDeclaration(field));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Manifest {
        Manifest {
            schema: MANIFEST_SCHEMA,
            id: "org.firecraft.palette-example".to_owned(),
            version: "0.1.0".to_owned(),
            api_major: 1,
            name: "Palette Example".to_owned(),
            author: "FireCraft".to_owned(),
            description: "Demonstrates extension metadata.".to_owned(),
            bundled: true,
            default_enabled: false,
            targets: vec![Target::Native, Target::Wasm],
            capabilities: vec![Capability::DocumentReadSummary],
        }
    }

    #[test]
    fn rejects_default_enabled_packages() {
        let mut manifest = sample();
        manifest.default_enabled = true;
        assert_eq!(manifest.validate(), Err(ManifestError::EnabledByDefault));
    }

    #[test]
    fn rejects_unknown_manifest_fields() {
        let source = r#"{"schema":1,"id":"org.example.test","version":"1","api_major":1,"name":"Test","author":"A","description":"D","bundled":false,"default_enabled":false,"targets":["native"],"capabilities":[],"entry":"run.js"}"#;
        assert!(matches!(
            Manifest::parse_json(source),
            Err(ManifestParseError::Json(_))
        ));
    }

    #[test]
    fn rejects_duplicate_capabilities() {
        let mut manifest = sample();
        manifest.capabilities = vec![Capability::DocumentReadSummary; 2];
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::DuplicateDeclaration("capabilities"))
        );
    }

    #[test]
    fn accepts_a_valid_disabled_manifest() {
        assert!(sample().validate().is_ok());
    }

    #[test]
    fn checked_in_template_uses_the_current_manifest_schema() {
        let manifest =
            Manifest::parse_json(include_str!("../../../extensions/template/manifest.json"));
        assert!(manifest.is_ok());
    }

    #[test]
    fn rejects_invalid_semver() {
        let mut manifest = sample();
        manifest.version = "1.0".to_owned();
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::InvalidField("version"))
        );
    }

    #[test]
    fn rejects_oversized_manifest_input_before_parsing() {
        let source = " ".repeat(MAX_MANIFEST_BYTES + 1);
        assert!(matches!(
            Manifest::parse_json(&source),
            Err(ManifestParseError::TooLarge)
        ));
    }
}
