use serde_json::Value;

use super::job::Status;
use super::runner::truncate;

pub const REASON_MAX: usize = 300;

pub fn verdict(messages: &[Value]) -> Status {
    let last = messages.iter().rfind(|m| m["role"] == "assistant");
    let result: Status = match last {
        None => Status::Error("pi gave no answer".to_string()),
        Some(message) => match message["stopReason"].as_str() {
            Some("stop") => Status::Done,
            Some("length") => Status::Error("output limit reached".to_string()),
            Some(stop) if stop == "error" || stop == "aborted" => {
                let detail = message["errorMessage"]
                    .as_str()
                    .map(reason)
                    .unwrap_or_default();
                if detail.is_empty() {
                    Status::Error(format!("pi stopped: {stop}"))
                } else {
                    Status::Error(detail)
                }
            }
            Some(other) => Status::Error(format!("pi stopped: {other}")),
            None => Status::Error("pi stopped: no reason".to_string()),
        },
    };
    debug_assert!(
        (result == Status::Done) == last.is_some_and(|m| m["stopReason"] == "stop"),
        "verdict: done only when the last answer stopped by itself"
    );
    result
}

pub fn reason(text: &str) -> String {
    let result: String = {
        let collapsed = text.split_whitespace().collect::<Vec<&str>>().join(" ");
        truncate(collapsed.as_str(), REASON_MAX)
    };
    debug_assert!(!result.contains('\n'), "reason: one line");
    result
}
