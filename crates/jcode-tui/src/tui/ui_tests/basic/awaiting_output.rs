// A sent prompt stays gray until the model starts answering it.

fn msg(role: &str) -> DisplayMessage {
    DisplayMessage {
        role: role.to_string(),
        content: "x".to_string(),
        tool_calls: vec![],
        duration_secs: None,
        title: None,
        tool_data: None,
    }
}

#[test]
fn last_prompt_is_gray_only_until_the_model_answers() {
    use crate::message::ConnectionPhase;
    use crate::tui::ui::viewport::awaiting_first_output;
    let state = |roles: &[&str], status: ProcessingStatus| TestState {
        display_messages: roles.iter().map(|r| msg(r)).collect(),
        status,
        ..Default::default()
    };
    // Sent, model busy or still connecting: gray, even with a system notice after it.
    assert!(awaiting_first_output(&state(&["user"], ProcessingStatus::Sending)));
    assert!(awaiting_first_output(&state(
        &["assistant", "user", "system"],
        ProcessingStatus::Connecting(ConnectionPhase::WaitingForResponse),
    )));
    // Output started, or the model already answered it: normal colour.
    assert!(!awaiting_first_output(&state(
        &["user"],
        ProcessingStatus::Connecting(ConnectionPhase::Streaming),
    )));
    assert!(!awaiting_first_output(&state(&["user"], ProcessingStatus::Streaming)));
    assert!(!awaiting_first_output(&state(&["user", "tool"], ProcessingStatus::Sending)));
    assert!(!awaiting_first_output(&state(&["user"], ProcessingStatus::Idle)));
}
