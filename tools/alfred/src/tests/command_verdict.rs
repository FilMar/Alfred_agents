use crate::command::verdict::{REASON_MAX, reason, verdict};

fn asked() -> serde_json::Value {
    serde_json::json!({"role": "user", "content": "write the file"})
}

fn answered(stop: &str) -> serde_json::Value {
    serde_json::json!({"role": "assistant", "content": [], "stopReason": stop})
}

fn failed(stop: &str, message: &str) -> serde_json::Value {
    serde_json::json!({
        "role": "assistant",
        "content": [],
        "stopReason": stop,
        "errorMessage": message
    })
}

fn shown(messages: &[serde_json::Value]) -> String {
    format!("{:?}", verdict(messages))
}

#[test]
fn verdict_done_only_when_the_last_answer_stopped_by_itself() {
    verdict(&[answered("stop")]);
}

#[test]
fn reason_stays_on_one_line() {
    reason("429 quota exceeded\nretry later");
}

#[test]
fn verdict_answers_table() {
    let cases: Vec<(Vec<serde_json::Value>, &str)> = vec![
        (vec![], "Error(\"pi gave no answer\")"),
        (vec![asked()], "Error(\"pi gave no answer\")"),
        (vec![answered("stop")], "Done"),
        (vec![asked(), answered("stop")], "Done"),
        (vec![answered("stop"), asked()], "Done"),
        (
            vec![serde_json::json!({
                "role": "assistant",
                "content": [{"type": "text", "text": "wrote the file"}],
                "stopReason": "stop"
            })],
            "Done",
        ),
        (
            vec![answered("stop"), failed("error", "boom")],
            "Error(\"boom\")",
        ),
        (vec![answered("length")], "Error(\"output limit reached\")"),
        (
            vec![failed("error", "429 quota exceeded\n")],
            "Error(\"429 quota exceeded\")",
        ),
        (vec![failed("aborted", "boom")], "Error(\"boom\")"),
        (vec![answered("error")], "Error(\"pi stopped: error\")"),
        (vec![failed("error", "")], "Error(\"pi stopped: error\")"),
        (vec![answered("aborted")], "Error(\"pi stopped: aborted\")"),
        (
            vec![failed("aborted", "  \n  ")],
            "Error(\"pi stopped: aborted\")",
        ),
        (vec![answered("toolUse")], "Error(\"pi stopped: toolUse\")"),
        (
            vec![serde_json::json!({"role": "assistant", "content": []})],
            "Error(\"pi stopped: no reason\")",
        ),
        (
            vec![serde_json::json!({
                "role": "assistant",
                "content": [],
                "stopReason": 42
            })],
            "Error(\"pi stopped: no reason\")",
        ),
        (
            vec![serde_json::json!({
                "role": "assistant",
                "content": [],
                "stopReason": null
            })],
            "Error(\"pi stopped: no reason\")",
        ),
    ];
    for (messages, expected) in cases {
        assert_eq!(shown(&messages), expected);
    }
}

#[test]
fn reason_one_line_table() {
    let cases: Vec<(&str, &str)> = vec![
        ("", ""),
        ("   \n  ", ""),
        ("429 quota exceeded\n", "429 quota exceeded"),
        ("\n\n429 quota exceeded\n", "429 quota exceeded"),
        ("  a\n\nb  ", "a b"),
        ("a \n b", "a b"),
        ("a b", "a b"),
    ];
    for (text, expected) in cases {
        assert_eq!(reason(text), expected);
    }
}

#[test]
fn reason_keeps_text_just_inside_the_limit() {
    let text = "x".repeat(REASON_MAX - 1);
    assert_eq!(reason(&text), text);
}

#[test]
fn reason_keeps_text_at_the_limit() {
    let text = "x".repeat(REASON_MAX);
    assert_eq!(reason(&text), text);
}

#[test]
fn reason_truncates_text_just_over_the_limit() {
    let text = "x".repeat(REASON_MAX + 1);
    let kept = "x".repeat(REASON_MAX);
    assert_eq!(reason(&text), format!("{kept}… [+1 chars]"));
}

#[test]
fn reason_truncates_text_far_over_the_limit() {
    let text = "x".repeat(REASON_MAX + 5);
    let kept = "x".repeat(REASON_MAX);
    assert_eq!(reason(&text), format!("{kept}… [+5 chars]"));
}
