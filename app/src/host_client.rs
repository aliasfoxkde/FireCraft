//! FireCraft ↔ WebOS host client — pure protocol logic.
//!
//! The shared host protocol contract:
//!
//! - Host → app requests arrive as `{ source: 'webos-host', requestId, type, bytes? }`;
//!   bytes only for `openDocument`, capped at [`MAX_HOST_BYTES`].
//!   Replies echo `{ source: 'firecraft', requestId, ok, error?, bytes? }`.
//! - App → host notifications are fire-and-forget:
//!   `{ source: 'firecraft', type: 'ready' | 'applied' | 'exportPng' }`.
//!
//! Everything here is pure and headless-testable. The window/postMessage glue
//! in `main.rs` (WASM only) converts ArrayBuffers into `Vec<u8>` and posts
//! replies back, pinned to the parent origin. The desktop build has no host.

use serde::{Deserialize, Serialize};

/// Source marker the app sets on every outbound message.
pub const APP_SOURCE: &str = "firecraft";
/// Source marker the host sets on every host-initiated message.
pub const HOST_SOURCE: &str = "webos-host";
/// Cap on incoming/outgoing document bytes (64 MiB).
pub const MAX_HOST_BYTES: u64 = 64 * 1024 * 1024;
/// Sanity cap on request id length.
pub const MAX_REQUEST_ID_LEN: usize = 128;

/// Message types the app may receive from the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostRequestType {
    Ready,
    Applied,
    Ping,
    OpenDocument,
    ExportPng,
    ExportDocument,
}

impl HostRequestType {
    /// All types the app knows how to handle, for exhaustive tests.
    pub const ALL: &'static [HostRequestType] = &[
        HostRequestType::Ready,
        HostRequestType::Applied,
        HostRequestType::Ping,
        HostRequestType::OpenDocument,
        HostRequestType::ExportPng,
        HostRequestType::ExportDocument,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            HostRequestType::Ready => "ready",
            HostRequestType::Applied => "applied",
            HostRequestType::Ping => "ping",
            HostRequestType::OpenDocument => "openDocument",
            HostRequestType::ExportPng => "exportPng",
            HostRequestType::ExportDocument => "exportDocument",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "ready" => HostRequestType::Ready,
            "applied" => HostRequestType::Applied,
            "ping" => HostRequestType::Ping,
            "openDocument" => HostRequestType::OpenDocument,
            "exportPng" => HostRequestType::ExportPng,
            "exportDocument" => HostRequestType::ExportDocument,
            _ => return None,
        })
    }

    /// Whether this type may carry document bytes.
    pub fn carries_bytes(self) -> bool {
        matches!(self, HostRequestType::OpenDocument)
    }

    /// Whether this is a notification (no reply expected from the app).
    pub fn is_notification(self) -> bool {
        matches!(
            self,
            HostRequestType::Ready | HostRequestType::Applied | HostRequestType::ExportPng
        )
    }
}

/// A validated host-initiated request (bytes already decoded to `Vec<u8>`
/// by the WASM glue).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRequest {
    pub request_id: String,
    pub message_type: HostRequestType,
    pub document_bytes: Option<Vec<u8>>,
}

/// Validate raw host-message parts into a [`HostRequest`]. Returns `None` to
/// refuse the message — the caller must not reply and must not act on it.
///
/// Rules:
/// - source must be exactly [`HOST_SOURCE`];
/// - request id must be non-empty and at most [`MAX_REQUEST_ID_LEN`] bytes;
/// - type must be a known [`HostRequestType`];
/// - bytes are only valid for `openDocument` and must fit [`MAX_HOST_BYTES`].
pub fn parse_request(
    source: &str,
    request_id: &str,
    message_type: &str,
    bytes: Option<Vec<u8>>,
) -> Option<HostRequest> {
    if source != HOST_SOURCE {
        return None;
    }
    let request_id = request_id.trim();
    if request_id.is_empty() || request_id.len() > MAX_REQUEST_ID_LEN {
        return None;
    }
    let message_type = HostRequestType::from_str(message_type)?;
    match bytes {
        Some(bytes) => {
            if !message_type.carries_bytes() {
                return None;
            }
            if bytes.len() as u64 > MAX_HOST_BYTES {
                return None;
            }
            Some(HostRequest {
                request_id: request_id.to_string(),
                message_type,
                document_bytes: Some(bytes),
            })
        }
        None => Some(HostRequest {
            request_id: request_id.to_string(),
            message_type,
            document_bytes: None,
        }),
    }
}

/// A correlated reply the app sends back to the host.
///
/// Replies deliberately carry no `type` field: the WebOS shell keys its
/// startup/autosave/export handlers off `type === 'ready' | 'applied' | 'exportPng'`,
/// so a correlated reply that reused those types would trigger spurious
/// restore/autosave/export cycles. Notifications are the only fire-and-forget
/// messages and are built by [`HostNotification`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostReply {
    pub request_id: String,
    pub ok: bool,
    pub error: Option<String>,
    pub bytes: Option<Vec<u8>>,
}

impl HostReply {
    pub fn ok(request_id: &str) -> Self {
        Self {
            request_id: request_id.to_string(),
            ok: true,
            error: None,
            bytes: None,
        }
    }

    pub fn ok_bytes(request_id: &str, bytes: Vec<u8>) -> Self {
        Self {
            request_id: request_id.to_string(),
            ok: true,
            error: None,
            bytes: Some(bytes),
        }
    }

    pub fn error(request_id: &str, error: impl Into<String>) -> Self {
        Self {
            request_id: request_id.to_string(),
            ok: false,
            error: Some(error.into()),
            bytes: None,
        }
    }
}

/// A fire-and-forget notification the app sends to the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostNotification {
    pub message_type: HostRequestType,
}

impl HostNotification {
    pub fn new(message_type: HostRequestType) -> Option<Self> {
        if !message_type.is_notification() {
            return None;
        }
        Some(Self { message_type })
    }

    pub fn type_str(&self) -> &'static str {
        self.message_type.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_request_accepts_valid_open_document() {
        let bytes = vec![1u8, 2, 3, 4];
        let req = parse_request(
            HOST_SOURCE,
            "req-1",
            "openDocument",
            Some(bytes.clone()),
        )
        .expect("valid request");
        assert_eq!(req.request_id, "req-1");
        assert_eq!(req.message_type, HostRequestType::OpenDocument);
        assert_eq!(req.document_bytes.as_deref(), Some(&bytes[..]));
    }

    #[test]
    fn parse_request_refuses_wrong_source() {
        assert!(parse_request("evil", "req-1", "ping", None).is_none());
        assert!(parse_request("firecraft", "req-1", "ping", None).is_none());
    }

    #[test]
    fn parse_request_refuses_unknown_type() {
        assert!(parse_request(HOST_SOURCE, "req-1", "destroy", None).is_none());
    }

    #[test]
    fn parse_request_refuses_empty_or_huge_request_id() {
        assert!(parse_request(HOST_SOURCE, "", "ping", None).is_none());
        assert!(parse_request(HOST_SOURCE, "   ", "ping", None).is_none());
        let huge = "x".repeat(MAX_REQUEST_ID_LEN + 1);
        assert!(parse_request(HOST_SOURCE, &huge, "ping", None).is_none());
    }

    #[test]
    fn parse_request_refuses_bytes_on_non_open_document() {
        let bytes = vec![0u8; 8];
        assert!(parse_request(HOST_SOURCE, "req-1", "ping", Some(bytes.clone())).is_none());
        assert!(parse_request(HOST_SOURCE, "req-1", "exportPng", Some(bytes.clone())).is_none());
        assert!(parse_request(HOST_SOURCE, "req-1", "exportDocument", Some(bytes.clone())).is_none());
    }

    #[test]
    fn parse_request_refuses_oversized_bytes() {
        let big = vec![0u8; (MAX_HOST_BYTES + 1) as usize];
        assert!(parse_request(HOST_SOURCE, "req-1", "openDocument", Some(big)).is_none());
    }

    #[test]
    fn parse_request_accepts_bytes_only_for_open_document() {
        let req = parse_request(HOST_SOURCE, "req-1", "openDocument", Some(vec![7u8; 3]));
        assert!(req.is_some());
        let req = parse_request(HOST_SOURCE, "req-1", "ping", None);
        assert!(req.is_some());
        assert!(req.unwrap().document_bytes.is_none());
    }

    #[test]
    fn request_type_round_trips() {
        for ty in HostRequestType::ALL {
            assert_eq!(HostRequestType::from_str(ty.as_str()), Some(*ty));
        }
    }

    #[test]
    fn notifications_are_ready_applied_export_png_only() {
        assert!(HostNotification::new(HostRequestType::Ready).is_some());
        assert!(HostNotification::new(HostRequestType::Applied).is_some());
        assert!(HostNotification::new(HostRequestType::ExportPng).is_some());
        assert!(HostNotification::new(HostRequestType::Ping).is_none());
        assert!(HostNotification::new(HostRequestType::OpenDocument).is_none());
        assert!(HostNotification::new(HostRequestType::ExportDocument).is_none());
    }

    #[test]
    fn reply_helpers_carry_request_id_and_bytes() {
        let ok = HostReply::ok("req-1");
        assert!(ok.ok && ok.error.is_none() && ok.bytes.is_none());
        let with_bytes = HostReply::ok_bytes("req-1", vec![1, 2]);
        assert_eq!(with_bytes.bytes.as_deref(), Some(&[1u8, 2][..]));
        let err = HostReply::error("req-1", "boom");
        assert!(!err.ok && err.error.as_deref() == Some("boom"));
    }

    #[test]
    fn reply_never_carries_type_or_notifications() {
        // The reply struct has no type field by construction — make sure a
        // built reply cannot accidentally be promoted into a notification.
        let reply = HostReply::ok_bytes("req-1", vec![1]);
        assert_eq!(reply.request_id, "req-1");
        assert!(reply.bytes.is_some());
    }
}
