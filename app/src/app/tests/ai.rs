use super::*;

// ---- Intelligence panel paths (task 18.4) ----
// The codebase forbids `unsafe`, so tests never mutate the process
// environment; the no-key path is exercised via an empty inline key
// only when the ambient variable is absent, which CI guarantees.

fn ai_fixture() -> FireCraft {
    let mut app = FireCraft::new(None);
    app.services.ai_key.clear();
    app.services.ai_model.clear();
    app.services.ai_prompt.clear();
    app.services.ai_base_url = "https://api.example.com/v1".to_string();
    app.services.ai_status.clear();
    app
}

/// Skips if the ambient env has the key set, since env mutation is
/// `unsafe` and forbidden here.
#[test]
fn ai_missing_key_is_rejected_without_channel() {
    if std::env::var("FIRECRAFT_AI_API_KEY").is_ok() {
        return; // ambient key set; cannot safely clear it in tests
    }
    let mut app = ai_fixture();
    app.services.ai_model = "test-model".to_string();
    app.services.ai_prompt = "What is selected?".to_string();
    app.start_ai_request();
    assert!(app.services.ai_rx.is_none(), "no channel without a key");
    assert!(
        app.services.ai_status.contains("Missing API key"),
        "status should name the missing key, got: {}",
        app.services.ai_status
    );
}

#[test]
fn ai_missing_model_is_rejected() {
    let mut app = ai_fixture();
    app.services.ai_key = "k".to_string();
    app.services.ai_model = "  ".to_string();
    app.services.ai_prompt = "hi".to_string();
    app.start_ai_request();
    assert!(app.services.ai_rx.is_none());
    assert!(
        app.services.ai_status.contains("Missing model"),
        "{}",
        app.services.ai_status
    );
}

#[test]
fn ai_empty_prompt_is_rejected() {
    let mut app = ai_fixture();
    app.services.ai_key = "k".to_string();
    app.services.ai_model = "m".to_string();
    app.services.ai_prompt = "   ".to_string();
    app.start_ai_request();
    assert!(app.services.ai_rx.is_none());
    assert!(
        app.services.ai_status.contains("Enter a question"),
        "{}",
        app.services.ai_status
    );
}

#[test]
fn ai_success_path_sets_response_and_clears_channel() {
    let mut app = ai_fixture();
    let (tx, rx) = std::sync::mpsc::channel();
    app.services.ai_rx = Some(rx);
    tx.send(Ok("Assistant answer.".to_string())).unwrap();
    app.poll_ai();
    let assistant = app
        .services
        .ai_chat_messages
        .last()
        .expect("assistant turn recorded");
    assert_eq!(assistant.role, AiChatRole::Assistant);
    assert_eq!(assistant.text, "Assistant answer.");
    assert_eq!(app.services.ai_status, "Response received.");
    assert!(app.services.ai_rx.is_none());
}

#[test]
fn ai_error_path_surfaces_status_without_fabricated_output() {
    let mut app = ai_fixture();
    let (tx, rx) = std::sync::mpsc::channel();
    app.services.ai_rx = Some(rx);
    tx.send(Err("Request failed (401).".to_string())).unwrap();
    app.poll_ai();
    let error_turn = app
        .services
        .ai_chat_messages
        .last()
        .expect("error turn recorded so the widget shows it");
    assert!(error_turn.text.contains("401"), "{}", error_turn.text);
    assert!(
        app.services.ai_status.contains("401"),
        "{}",
        app.services.ai_status
    );
    assert!(app.services.ai_rx.is_none());
}

#[test]
fn ai_worker_disconnect_reports_stopped() {
    let mut app = ai_fixture();
    let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
    app.services.ai_rx = Some(rx);
    drop(tx);
    app.poll_ai();
    assert!(
        app.services.ai_status.contains("worker stopped"),
        "{}",
        app.services.ai_status
    );
    assert!(app.services.ai_rx.is_none());
}

#[test]
fn ai_inflight_request_blocks_new_start() {
    let mut app = ai_fixture();
    let (_tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
    app.services.ai_rx = Some(rx);
    app.services.ai_key = "k".to_string();
    app.services.ai_model = "m".to_string();
    app.services.ai_prompt = "q".to_string();
    app.start_ai_request();
    assert!(
        app.services.ai_rx.is_some(),
        "existing in-flight request should be preserved"
    );
}

#[test]
fn ai_extract_content_parses_provider_shapes() {
    assert_eq!(
        ai_extract_content(r#"{"choices":[{"message":{"content":"Hello"}}]"#),
        Some("Hello".to_string())
    );
    assert_eq!(
        ai_extract_content(r#"{"error":{"message":"bad key"}}"#),
        None,
        "no content field means no fabricated answer"
    );
    assert_eq!(ai_extract_content("not json"), None);
}
