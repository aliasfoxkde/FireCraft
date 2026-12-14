#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreachable
)]
use super::*;

// --- Host protocol: handle_host_request ---

fn host_request(
    message_type: crate::host_client::HostRequestType,
    bytes: Option<Vec<u8>>,
) -> crate::host_client::HostRequest {
    crate::host_client::HostRequest {
        request_id: Some("req-1".to_string()),
        message_type,
        document_bytes: bytes,
        apply_name: None,
        apply_payload: None,
    }
}

fn host_reply(
    app: &mut FireCraft,
    ty: crate::host_client::HostRequestType,
    bytes: Option<Vec<u8>>,
) -> crate::host_client::HostReply {
    app.handle_host_request(&host_request(ty, bytes))
}

#[test]
fn host_ping_replies_ok_and_notifies_ready() {
    let mut app = FireCraft::new(None);
    let reply = host_reply(&mut app, crate::host_client::HostRequestType::Ping, None);
    assert!(reply.ok);
    assert_eq!(reply.request_id.as_deref(), Some("req-1"));
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Ready
        && n.ok == Some(true)));
}

#[test]
fn host_open_document_requires_bytes() {
    let mut app = FireCraft::new(None);
    let reply = host_reply(
        &mut app,
        crate::host_client::HostRequestType::OpenDocument,
        None,
    );
    assert!(!reply.ok);
    assert!(reply.error.unwrap().contains("bytes"));
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Opened
        && n.ok == Some(false)));
}

#[test]
fn host_open_document_loads_document_and_replies_ok() {
    let mut app = FireCraft::new(None);
    let dir =
        std::env::temp_dir().join(format!("firecraft-host-open-{}.fw.png", std::process::id()));
    let bytes = crate::formats::save_bytes(&app.doc().clone(), &dir).expect("encode a document");
    let reply = host_reply(
        &mut app,
        crate::host_client::HostRequestType::OpenDocument,
        Some(bytes),
    );
    assert!(reply.ok, "{:?}", reply.error);
    assert_eq!(reply.request_id.as_deref(), Some("req-1"));
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Opened
        && n.ok == Some(true)));
}

#[test]
fn host_export_png_replies_with_png_bytes_and_notifies_png() {
    let mut app = FireCraft::new(None);
    let reply = host_reply(
        &mut app,
        crate::host_client::HostRequestType::ExportPng,
        None,
    );
    assert!(reply.ok, "{:?}", reply.error);
    let bytes = reply.bytes.expect("exportPng reply carries bytes");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Png
        && n.bytes.as_deref() == Some(&bytes[..])));
}

#[test]
fn host_export_document_replies_with_layered_png_and_notifies_document() {
    let mut app = FireCraft::new(None);
    let reply = host_reply(
        &mut app,
        crate::host_client::HostRequestType::ExportDocument,
        None,
    );
    assert!(reply.ok, "{:?}", reply.error);
    let bytes = reply.bytes.expect("exportDocument reply carries bytes");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert!(
        bytes.len() > 100,
        "layered PNG carries an embedded project payload"
    );
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Document
        && n.bytes.as_deref() == Some(&bytes[..])));
}

fn apply_request(apply_name: &str, payload: serde_json::Value) -> crate::host_client::HostRequest {
    crate::host_client::HostRequest {
        request_id: Some("req-1".to_string()),
        message_type: crate::host_client::HostRequestType::Apply,
        document_bytes: None,
        apply_name: Some(apply_name.to_string()),
        apply_payload: Some(payload),
    }
}

#[test]
fn host_apply_create_path_creates_object_and_notifies_applied() {
    let mut app = FireCraft::new(None);
    let before = app.doc().page().layers[0].objects.len();
    let request = apply_request(
        "object.createPath",
        serde_json::json!({"kind": "rect", "x": 10.0, "y": 10.0, "width": 40.0, "height": 20.0, "page": 0, "layer": 0, "cell": 0}),
    );
    let reply = app.handle_host_request(&request);
    assert!(reply.ok, "{:?}", reply.error);
    assert_eq!(app.doc().page().layers[0].objects.len(), before + 1);
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Applied
        && n.ok == Some(true)));
}

#[test]
fn host_apply_rejects_bad_payload_and_notifies_failed_applied() {
    let mut app = FireCraft::new(None);
    let request = apply_request(
        "object.createPath",
        serde_json::json!({"kind": "triangle", "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0}),
    );
    let reply = app.handle_host_request(&request);
    assert!(!reply.ok);
    let notifications = crate::take_host_notifications();
    assert!(notifications.iter().any(|n| n.message_type
        == crate::host_client::HostNotificationType::Applied
        && n.ok == Some(false)));
}

#[test]
fn host_apply_catalog_command_replies_ok() {
    let mut app = FireCraft::new(None);
    let request = apply_request("view.fitInWindow", serde_json::json!({}));
    let reply = app.handle_host_request(&request);
    assert!(reply.ok, "{:?}", reply.error);
}

#[test]
fn host_apply_requires_name() {
    let mut app = FireCraft::new(None);
    let request = crate::host_client::HostRequest {
        request_id: Some("req-1".to_string()),
        message_type: crate::host_client::HostRequestType::Apply,
        document_bytes: None,
        apply_name: None,
        apply_payload: None,
    };
    let reply = app.handle_host_request(&request);
    assert!(!reply.ok);
}
