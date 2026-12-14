//! FireCraft ↔ WebOS host client — pure protocol logic.
//!
//! The shared host contract (WebOS repo: `webos/src/shell/EmbedFrame.jsx` and
//! `webos/src/os/bridge.js`):
//!
//! - **Inbound (host → app)**: `{ source: 'webos-host', requestId?, type, bytes?, name?, payload? }`.
//!   `requestId` is optional (the legacy contract also allows a bare ArrayBuffer, which is
//!   shorthand for `openDocument` with no `requestId`). `bytes` are only valid for
//!   `openDocument`; `name`+`payload` are only valid for `apply`.
//! - **Outbound replies (app → host)**: `{ source: 'firecraft', requestId?, ok, error?, bytes? }`,
//!   correlated to the inbound `requestId`. Replies deliberately carry no `type` field —
//!   the shell keys its restore/autosave/export handlers off typed notifications, so a typed
//!   reply would trigger spurious cycles.
//! - **Outbound notifications (app → host)**: `{ source: 'firecraft', type, ok?, error?, bytes? }`,
//!   fire-and-forget. `ready` (shell up / ping answer), `opened` (openDocument outcome),
//!   `applied` (apply outcome — the shell autosaves on this), `png` (exportPng payload),
//!   `document` (exportDocument payload), and `exportPng` (user-requested PNG export, which the
//!   shell turns into a save dialog via its onExportRequest callback).

/// Source marker the app sets on every outbound message.
#[cfg(target_arch = "wasm32")]
pub const APP_SOURCE: &str = "firecraft";
/// Source marker the host sets on every host-initiated message.
pub const HOST_SOURCE: &str = "webos-host";
/// Cap on incoming/outgoing document bytes (64 MiB).
pub const MAX_HOST_BYTES: u64 = 64 * 1024 * 1024;
/// Sanity cap on request id length.
pub const MAX_REQUEST_ID_LEN: usize = 128;
/// Cap on the apply command name.
pub const MAX_APPLY_NAME_LEN: usize = 256;
/// Cap on the serialized apply payload.
pub const MAX_PAYLOAD_BYTES: usize = 1024 * 1024;

/// Message types the app may receive from the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRequestType {
    /// Host supplies the document bytes to load (the restore path).
    OpenDocument,
    /// Host asks the app to run a named command with an optional payload.
    Apply,
    /// Host asks the app to render the current document as a PNG.
    ExportPng,
    /// Host asks the app to save the current document.
    ExportDocument,
    /// Host liveness probe.
    Ping,
}

impl HostRequestType {
    /// All types the app knows how to handle, for exhaustive tests.
    #[cfg(test)]
    pub const ALL: &'static [HostRequestType] = &[
        HostRequestType::OpenDocument,
        HostRequestType::Apply,
        HostRequestType::ExportPng,
        HostRequestType::ExportDocument,
        HostRequestType::Ping,
    ];

    #[cfg(test)]
    pub fn as_str(self) -> &'static str {
        match self {
            HostRequestType::OpenDocument => "openDocument",
            HostRequestType::Apply => "apply",
            HostRequestType::ExportPng => "exportPng",
            HostRequestType::ExportDocument => "exportDocument",
            HostRequestType::Ping => "ping",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "openDocument" => HostRequestType::OpenDocument,
            "apply" => HostRequestType::Apply,
            "exportPng" => HostRequestType::ExportPng,
            "exportDocument" => HostRequestType::ExportDocument,
            "ping" => HostRequestType::Ping,
            _ => return None,
        })
    }
}

/// A validated host-initiated request (bytes already decoded to `Vec<u8>`
/// by the WASM glue).
#[derive(Debug, Clone, PartialEq)]
pub struct HostRequest {
    pub request_id: Option<String>,
    pub message_type: HostRequestType,
    pub document_bytes: Option<Vec<u8>>,
    pub apply_name: Option<String>,
    pub apply_payload: Option<serde_json::Value>,
}

impl HostRequest {
    /// Bare openDocument shorthand: a host may send a bare ArrayBuffer instead of a
    /// message object, meaning "load these document bytes".
    pub fn open_document_shorthand(bytes: Vec<u8>) -> Option<Self> {
        if bytes.len() as u64 > MAX_HOST_BYTES {
            return None;
        }
        Some(Self {
            request_id: None,
            message_type: HostRequestType::OpenDocument,
            document_bytes: Some(bytes),
            apply_name: None,
            apply_payload: None,
        })
    }
}

/// Raw parts of a host-initiated message, before validation. The glue extracts these
/// from the incoming `postMessage` event (object shape or bare ArrayBuffer).
#[derive(Debug, Clone, Default)]
pub struct RawHostMessage {
    pub source: String,
    pub request_id: Option<String>,
    pub message_type: String,
    pub document_bytes: Option<Vec<u8>>,
    pub apply_name: Option<String>,
    pub apply_payload: Option<serde_json::Value>,
}

/// Validate raw host-message parts into a [`HostRequest`]. Returns `None` to refuse the
/// message — the caller must not reply and must not act on it.
///
/// Rules:
/// - source must be exactly [`HOST_SOURCE`];
/// - type must be a known [`HostRequestType`];
/// - request id, when present, must be non-empty and at most [`MAX_REQUEST_ID_LEN`] bytes;
/// - bytes are only valid for `openDocument` and must fit [`MAX_HOST_BYTES`];
/// - `apply` requires a non-empty command name (at most [`MAX_APPLY_NAME_LEN`]) and an
///   optional payload whose serialized JSON is at most [`MAX_PAYLOAD_BYTES`];
/// - `name`/`payload` are refused on every other type, and bytes are refused there too.
pub fn parse_request(raw: RawHostMessage) -> Option<HostRequest> {
    if raw.source != HOST_SOURCE {
        return None;
    }
    let message_type = HostRequestType::from_str(raw.message_type.as_str())?;

    let request_id = match raw.request_id {
        Some(id) => {
            let id = id.trim();
            if id.is_empty() || id.len() > MAX_REQUEST_ID_LEN {
                return None;
            }
            Some(id.to_string())
        }
        None => None,
    };

    let payload_ok = match &raw.apply_payload {
        Some(payload) => serde_json::to_vec(payload)
            .map(|bytes| bytes.len() <= MAX_PAYLOAD_BYTES)
            .unwrap_or(false),
        None => true,
    };
    if !payload_ok {
        return None;
    }

    let request = match message_type {
        HostRequestType::OpenDocument => {
            if raw.apply_name.is_some() || raw.apply_payload.is_some() {
                return None;
            }
            let bytes = raw.document_bytes?;
            if bytes.len() as u64 > MAX_HOST_BYTES {
                return None;
            }
            HostRequest {
                request_id,
                message_type,
                document_bytes: Some(bytes),
                apply_name: None,
                apply_payload: None,
            }
        }
        HostRequestType::Apply => {
            if raw.document_bytes.is_some() {
                return None;
            }
            let name = raw.apply_name?;
            let name = name.trim();
            if name.is_empty() || name.len() > MAX_APPLY_NAME_LEN {
                return None;
            }
            HostRequest {
                request_id,
                message_type,
                document_bytes: None,
                apply_name: Some(name.to_string()),
                apply_payload: raw.apply_payload,
            }
        }
        HostRequestType::ExportPng | HostRequestType::ExportDocument | HostRequestType::Ping => {
            if raw.document_bytes.is_some()
                || raw.apply_name.is_some()
                || raw.apply_payload.is_some()
            {
                return None;
            }
            HostRequest {
                request_id,
                message_type,
                document_bytes: None,
                apply_name: None,
                apply_payload: None,
            }
        }
    };

    Some(request)
}

/// A correlated reply the app sends back to the host.
///
/// Replies never carry a `type` field: the WebOS shell keys its startup/autosave/export
/// handlers off `type === 'ready' | 'applied' | 'exportPng'` notifications, so a typed
/// reply would trigger spurious restore/autosave/export cycles. Notifications are the only
/// fire-and-forget messages and are built by [`HostNotification`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostReply {
    pub request_id: Option<String>,
    pub ok: bool,
    pub error: Option<String>,
    pub bytes: Option<Vec<u8>>,
}

impl HostReply {
    pub fn ok(request_id: Option<&str>) -> Self {
        Self {
            request_id: request_id.map(str::to_string),
            ok: true,
            error: None,
            bytes: None,
        }
    }

    pub fn ok_bytes(request_id: Option<&str>, bytes: Vec<u8>) -> Self {
        Self {
            request_id: request_id.map(str::to_string),
            ok: true,
            error: None,
            bytes: Some(bytes),
        }
    }

    pub fn error(request_id: Option<&str>, error: impl Into<String>) -> Self {
        Self {
            request_id: request_id.map(str::to_string),
            ok: false,
            error: Some(error.into()),
            bytes: None,
        }
    }
}

/// Notification types the app may send to the host (fire-and-forget).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostNotificationType {
    /// Shell is up (startup or ping answer).
    Ready,
    /// openDocument outcome.
    Opened,
    /// apply outcome — the shell autosaves on this.
    Applied,
    /// exportPng payload.
    Png,
    /// exportDocument payload.
    Document,
    /// User-requested PNG export (the shell offers a save dialog via onExportRequest).
    ExportPng,
}

impl HostNotificationType {
    #[cfg(test)]
    pub const ALL: &'static [HostNotificationType] = &[
        HostNotificationType::Ready,
        HostNotificationType::Opened,
        HostNotificationType::Applied,
        HostNotificationType::Png,
        HostNotificationType::Document,
        HostNotificationType::ExportPng,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            HostNotificationType::Ready => "ready",
            HostNotificationType::Opened => "opened",
            HostNotificationType::Applied => "applied",
            HostNotificationType::Png => "png",
            HostNotificationType::Document => "document",
            HostNotificationType::ExportPng => "exportPng",
        }
    }

    #[cfg(test)]
    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "ready" => HostNotificationType::Ready,
            "opened" => HostNotificationType::Opened,
            "applied" => HostNotificationType::Applied,
            "png" => HostNotificationType::Png,
            "document" => HostNotificationType::Document,
            "exportPng" => HostNotificationType::ExportPng,
            _ => return None,
        })
    }
}

/// A fire-and-forget notification the app sends to the host.
#[derive(Debug, Clone, PartialEq)]
pub struct HostNotification {
    pub message_type: HostNotificationType,
    pub ok: Option<bool>,
    pub error: Option<String>,
    pub bytes: Option<Vec<u8>>,
}

impl HostNotification {
    /// Shell-up notification (startup or ping answer).
    pub fn ready() -> Self {
        Self {
            message_type: HostNotificationType::Ready,
            ok: Some(true),
            error: None,
            bytes: None,
        }
    }

    pub fn opened(ok: bool, error: Option<&str>) -> Self {
        Self {
            message_type: HostNotificationType::Opened,
            ok: Some(ok),
            error: error.map(str::to_string),
            bytes: None,
        }
    }

    pub fn applied(ok: bool, error: Option<&str>) -> Self {
        Self {
            message_type: HostNotificationType::Applied,
            ok: Some(ok),
            error: error.map(str::to_string),
            bytes: None,
        }
    }

    pub fn png(bytes: Vec<u8>) -> Self {
        Self {
            message_type: HostNotificationType::Png,
            ok: None,
            error: None,
            bytes: Some(bytes),
        }
    }

    pub fn document(bytes: Vec<u8>) -> Self {
        Self {
            message_type: HostNotificationType::Document,
            ok: None,
            error: None,
            bytes: Some(bytes),
        }
    }

    /// User-requested PNG export trigger.
    pub fn export_png() -> Self {
        Self {
            message_type: HostNotificationType::ExportPng,
            ok: None,
            error: None,
            bytes: None,
        }
    }
}

/// The postMessage target origin for an outbound message. A message carrying
/// document bytes must never leave for an unpinned origin; an inert message
/// (status flags, errors) may fall back to the wildcard when the host origin
/// is not yet known — a cross-origin parent refuses `parent.location()`.
pub fn reply_target_origin(pinned: Option<&str>, carries_bytes: bool) -> Option<String> {
    match pinned {
        Some(origin) => Some(origin.to_owned()),
        None if !carries_bytes => Some("*".to_owned()),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        clippy::unwrap_used,
        clippy::panic,
        clippy::unreachable
    )]
    use super::*;

    fn mk_raw(message_type: &str) -> RawHostMessage {
        RawHostMessage {
            source: HOST_SOURCE.to_string(),
            request_id: Some("req-1".to_string()),
            message_type: message_type.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn open_document_requires_bytes_within_cap() {
        let mut raw = mk_raw("openDocument");
        raw.document_bytes = Some(vec![1u8, 2, 3]);
        let req = parse_request(raw).expect("valid request");
        assert_eq!(req.request_id.as_deref(), Some("req-1"));
        assert_eq!(req.message_type, HostRequestType::OpenDocument);
        assert_eq!(req.document_bytes.as_deref(), Some(&[1u8, 2, 3][..]));

        let raw = mk_raw("openDocument");
        assert!(
            parse_request(raw).is_none(),
            "openDocument without bytes must refuse"
        );

        let mut raw = mk_raw("openDocument");
        raw.document_bytes = Some(vec![0u8; (MAX_HOST_BYTES + 1) as usize]);
        assert!(parse_request(raw).is_none(), "oversized bytes must refuse");
    }

    #[test]
    fn open_document_shorthand_carries_no_request_id() {
        let req = HostRequest::open_document_shorthand(vec![7u8; 3]).expect("valid");
        assert_eq!(req.request_id, None);
        assert_eq!(req.message_type, HostRequestType::OpenDocument);
        assert_eq!(req.document_bytes.as_deref(), Some(&[7u8; 3][..]));
        assert!(
            HostRequest::open_document_shorthand(vec![0u8; (MAX_HOST_BYTES + 1) as usize])
                .is_none()
        );
    }

    #[test]
    fn apply_requires_name_and_caps_payload() {
        let mut raw = mk_raw("apply");
        raw.apply_name = Some("object.createPath".to_string());
        raw.apply_payload = Some(serde_json::json!({"kind": "rect", "x": 1.0}));
        let req = parse_request(raw).expect("valid apply");
        assert_eq!(req.apply_name.as_deref(), Some("object.createPath"));
        assert!(req.apply_payload.is_some());

        let raw = mk_raw("apply");
        assert!(
            parse_request(raw).is_none(),
            "apply without a name must refuse"
        );

        let mut raw = mk_raw("apply");
        raw.apply_name = Some("   ".to_string());
        assert!(parse_request(raw).is_none(), "blank name must refuse");

        let mut raw = mk_raw("apply");
        raw.apply_name = Some("x".repeat(MAX_APPLY_NAME_LEN + 1));
        assert!(parse_request(raw).is_none(), "oversized name must refuse");

        let mut raw = mk_raw("apply");
        raw.apply_name = Some("object.createPath".to_string());
        raw.apply_payload = Some(serde_json::json!({"big": "x".repeat(MAX_PAYLOAD_BYTES)}));
        assert!(
            parse_request(raw).is_none(),
            "oversized payload must refuse"
        );
    }

    #[test]
    fn bytes_are_refused_on_non_open_document_types() {
        for ty in ["apply", "exportPng", "exportDocument", "ping"] {
            let mut raw = mk_raw(ty);
            raw.document_bytes = Some(vec![1u8; 4]);
            assert!(parse_request(raw).is_none(), "{ty} must refuse bytes");
        }
    }

    #[test]
    fn name_and_payload_are_refused_on_non_apply_types() {
        let mut raw = mk_raw("ping");
        raw.apply_name = Some("document.new".to_string());
        assert!(parse_request(raw).is_none(), "ping must refuse a name");

        let mut raw = mk_raw("openDocument");
        raw.document_bytes = Some(vec![1u8; 4]);
        raw.apply_payload = Some(serde_json::json!({}));
        assert!(
            parse_request(raw).is_none(),
            "openDocument must refuse a payload"
        );

        let mut raw = mk_raw("exportPng");
        raw.apply_name = Some("document.new".to_string());
        assert!(parse_request(raw).is_none(), "exportPng must refuse a name");
    }

    #[test]
    fn wrong_source_and_unknown_type_are_refused() {
        let mut raw = mk_raw("ping");
        raw.source = "firecraft".to_string();
        assert!(parse_request(raw).is_none());
        let mut raw = mk_raw("ping");
        raw.source = "evil".to_string();
        assert!(parse_request(raw).is_none());

        let raw = mk_raw("destroy");
        assert!(parse_request(raw).is_none());
    }

    #[test]
    fn request_id_is_optional_and_capped() {
        let mut raw = mk_raw("ping");
        raw.request_id = None;
        let req = parse_request(raw).expect("request id is optional");
        assert!(req.request_id.is_none());

        let mut raw = mk_raw("ping");
        raw.request_id = Some("   ".to_string());
        assert!(parse_request(raw).is_none(), "blank request id must refuse");

        let mut raw = mk_raw("ping");
        raw.request_id = Some("x".repeat(MAX_REQUEST_ID_LEN + 1));
        assert!(
            parse_request(raw).is_none(),
            "oversized request id must refuse"
        );
    }

    #[test]
    fn request_type_round_trips() {
        for ty in HostRequestType::ALL {
            assert_eq!(HostRequestType::from_str(ty.as_str()), Some(*ty));
        }
    }

    #[test]
    fn notification_type_round_trips() {
        for ty in HostNotificationType::ALL {
            assert_eq!(HostNotificationType::from_str(ty.as_str()), Some(*ty));
        }
    }

    #[test]
    fn reply_helpers_carry_request_id_and_bytes() {
        let ok = HostReply::ok(Some("req-1"));
        assert!(
            ok.ok
                && ok.error.is_none()
                && ok.bytes.is_none()
                && ok.request_id.as_deref() == Some("req-1")
        );
        let with_bytes = HostReply::ok_bytes(Some("req-1"), vec![1, 2]);
        assert_eq!(with_bytes.bytes.as_deref(), Some(&[1u8, 2][..]));
        let err = HostReply::error(None, "boom");
        assert!(!err.ok && err.error.as_deref() == Some("boom") && err.request_id.is_none());
    }

    #[test]
    fn notifications_carry_outcome_and_bytes() {
        assert!(HostNotification::ready().ok == Some(true));
        assert_eq!(
            HostNotification::opened(true, None).message_type,
            HostNotificationType::Opened
        );
        assert_eq!(
            HostNotification::applied(false, Some("no"))
                .error
                .as_deref(),
            Some("no")
        );
        assert_eq!(
            HostNotification::png(vec![1]).bytes.as_deref(),
            Some(&[1u8][..])
        );
        assert_eq!(
            HostNotification::document(vec![2]).message_type,
            HostNotificationType::Document
        );
        assert!(HostNotification::export_png().bytes.is_none());
    }

    #[test]
    fn a_pinned_origin_always_wins() {
        assert_eq!(
            reply_target_origin(Some("https://host.example"), true).as_deref(),
            Some("https://host.example")
        );
        assert_eq!(
            reply_target_origin(Some("https://host.example"), false).as_deref(),
            Some("https://host.example")
        );
    }

    #[test]
    fn an_unpinned_origin_gets_the_wildcard_only_for_inert_messages() {
        assert_eq!(reply_target_origin(None, false).as_deref(), Some("*"));
        assert_eq!(reply_target_origin(None, true), None);
    }

    #[test]
    fn reply_never_carries_type() {
        let reply = HostReply::ok_bytes(Some("req-1"), vec![1]);
        assert_eq!(reply.request_id.as_deref(), Some("req-1"));
        assert!(reply.bytes.is_some());
    }
}
