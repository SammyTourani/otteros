use otter_claude::TurnEvent;

#[test]
fn test_streaming_with_thinking() {
    let sse_data = r#"event: message_start
data: {"message": {"id": "msg_001", "model": "claude-opus-5"}, "type": "message_start"}

event: content_block_start
data: {"type": "content_block_start", "index": 0, "content_block": {"type": "thinking"}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "I need to think about this"}}

event: content_block_stop
data: {"type": "content_block_stop", "index": 0}

event: content_block_start
data: {"type": "content_block_start", "index": 1, "content_block": {"type": "text"}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "The answer is clear."}}

event: content_block_stop
data: {"type": "content_block_stop", "index": 1}

event: message_delta
data: {"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 20}}

event: message_stop
data: {"type": "message_stop"}

"#;

    let mut parser = otter_claude::response::StreamParser::new();
    parser.feed(sse_data.as_bytes());

    let mut thinking_found = false;
    let mut text_found = false;
    let mut stop_found = false;

    while let Some(event) = parser.next_event() {
        match event {
            TurnEvent::Thinking { .. } => thinking_found = true,
            TurnEvent::Text { .. } => text_found = true,
            TurnEvent::Stop { .. } => stop_found = true,
            _ => {}
        }
    }

    assert!(thinking_found, "Should find thinking blocks");
    assert!(text_found, "Should find text blocks");
    assert!(stop_found, "Should find stop event");
}

#[test]
fn test_fallback_block_handling() {
    let sse_data = r#"event: message_start
data: {"message": {"id": "msg_001", "model": "claude-3-sonnet"}, "type": "message_start"}

event: content_block_start
data: {"type": "content_block_start", "index": 0, "content_block": {"type": "fallback", "reason": "overloaded"}}

event: content_block_stop
data: {"type": "content_block_stop", "index": 0}

event: content_block_start
data: {"type": "content_block_start", "index": 1, "content_block": {"type": "text"}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "Fallback response"}}

event: content_block_stop
data: {"type": "content_block_stop", "index": 1}

event: message_delta
data: {"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 10}}

event: message_stop
data: {"type": "message_stop"}

"#;

    let mut parser = otter_claude::response::StreamParser::new();
    parser.feed(sse_data.as_bytes());

    // Parse all events to populate the fields
    let _events: Vec<_> = core::iter::from_fn(|| parser.next_event()).collect();

    let result = parser.finalize();

    // The model field should reflect the fallback model
    assert_eq!(result.model, "claude-3-sonnet", "Should have model name from message_start");
}
